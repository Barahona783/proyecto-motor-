use crate::memory_budget::{MemoryBudget, MemoryBudgetError};
use serde::{Deserialize, Serialize};
use std::any::Any;
use std::collections::HashMap;
use std::error::Error;
use std::fmt::{Display, Formatter};
use std::sync::{Arc, Mutex, Weak};

pub type ResourceData = Arc<dyn Any + Send + Sync>;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ResourceDescriptor {
    pub id: String,
    pub kind: String,
    pub source: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub estimated_bytes: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scope: Option<String>,
}

pub struct LoadedResource {
    pub data: ResourceData,
    pub byte_size: u64,
}

pub trait ResourceLoader: Send + Sync {
    fn load(&self, descriptor: &ResourceDescriptor) -> Result<LoadedResource, String>;

    fn dispose(&self, _data: ResourceData) -> Result<(), String> {
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ResourceError {
    EmptyId,
    EmptyKind,
    DescriptorConflict(String),
    LoaderAlreadyRegistered(String),
    LoaderNotFound(String),
    ResourceNotFound(String),
    LoadFailed(String),
    DisposeFailed(String),
    ActiveLeases { id: String, count: usize },
    Budget(MemoryBudgetError),
}

impl Display for ResourceError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::EmptyId => write!(formatter, "resource ID cannot be empty"),
            Self::EmptyKind => write!(formatter, "resource kind cannot be empty"),
            Self::DescriptorConflict(id) => {
                write!(
                    formatter,
                    "resource ID {id:?} was registered with a different descriptor"
                )
            }
            Self::LoaderAlreadyRegistered(kind) => {
                write!(
                    formatter,
                    "a loader for resource kind {kind:?} is already registered"
                )
            }
            Self::LoaderNotFound(kind) => {
                write!(
                    formatter,
                    "no loader is registered for resource kind {kind:?}"
                )
            }
            Self::ResourceNotFound(id) => write!(formatter, "resource {id:?} is not registered"),
            Self::LoadFailed(message) => write!(formatter, "resource load failed: {message}"),
            Self::DisposeFailed(message) => {
                write!(formatter, "resource disposal failed: {message}")
            }
            Self::ActiveLeases { id, count } => {
                write!(
                    formatter,
                    "resource {id:?} still has {count} active lease(s)"
                )
            }
            Self::Budget(error) => Display::fmt(error, formatter),
        }
    }
}

impl Error for ResourceError {}

impl From<MemoryBudgetError> for ResourceError {
    fn from(error: MemoryBudgetError) -> Self {
        Self::Budget(error)
    }
}

struct ResourceRecord {
    descriptor: ResourceDescriptor,
    data: Option<ResourceData>,
    byte_size: u64,
    leases: usize,
}

struct PoolInner {
    loaders: HashMap<String, Arc<dyn ResourceLoader>>,
    records: HashMap<String, ResourceRecord>,
    budget: MemoryBudget,
}

#[derive(Clone)]
pub struct ResourcePool {
    inner: Arc<Mutex<PoolInner>>,
}

impl ResourcePool {
    pub fn new(max_memory_bytes: Option<u64>) -> Self {
        Self {
            inner: Arc::new(Mutex::new(PoolInner {
                loaders: HashMap::new(),
                records: HashMap::new(),
                budget: MemoryBudget::new(max_memory_bytes),
            })),
        }
    }

    pub fn register_loader(
        &self,
        loader: Arc<dyn ResourceLoader>,
        kind: impl Into<String>,
    ) -> Result<(), ResourceError> {
        let kind = kind.into();
        if kind.is_empty() {
            return Err(ResourceError::EmptyKind);
        }
        let mut inner = self.lock();
        if inner.loaders.contains_key(&kind) {
            return Err(ResourceError::LoaderAlreadyRegistered(kind));
        }
        inner.loaders.insert(kind, loader);
        Ok(())
    }

    pub fn register_descriptor(&self, descriptor: ResourceDescriptor) -> Result<(), ResourceError> {
        validate_descriptor(&descriptor)?;
        let mut inner = self.lock();
        match inner.records.get(&descriptor.id) {
            Some(record) if record.descriptor != descriptor => {
                Err(ResourceError::DescriptorConflict(descriptor.id))
            }
            Some(_) => Ok(()),
            None => {
                inner.records.insert(
                    descriptor.id.clone(),
                    ResourceRecord {
                        descriptor,
                        data: None,
                        byte_size: 0,
                        leases: 0,
                    },
                );
                Ok(())
            }
        }
    }

    pub fn acquire(&self, id: &str) -> Result<ResourceLease, ResourceError> {
        let mut inner = self.lock();
        let descriptor = inner
            .records
            .get(id)
            .ok_or_else(|| ResourceError::ResourceNotFound(id.to_owned()))?
            .descriptor
            .clone();

        if let Some(record) = inner.records.get_mut(id)
            && let Some(data) = record.data.as_ref()
        {
            record.leases += 1;
            return Ok(ResourceLease {
                id: id.to_owned(),
                data: Arc::clone(data),
                pool: Arc::downgrade(&self.inner),
            });
        }

        let loader = inner
            .loaders
            .get(&descriptor.kind)
            .cloned()
            .ok_or_else(|| ResourceError::LoaderNotFound(descriptor.kind.clone()))?;

        let reservation = descriptor.estimated_bytes.unwrap_or(0);
        inner.budget.try_allocate(reservation)?;
        let loaded = match loader.load(&descriptor) {
            Ok(loaded) => loaded,
            Err(error) => {
                inner.budget.release(reservation)?;
                return Err(ResourceError::LoadFailed(error));
            }
        };

        if loaded.byte_size > reservation {
            if let Err(budget_error) = inner.budget.try_allocate(loaded.byte_size - reservation) {
                let dispose_result = loader.dispose(Arc::clone(&loaded.data));
                inner.budget.release(reservation)?;
                return match dispose_result {
                    Ok(()) => Err(ResourceError::Budget(budget_error)),
                    Err(dispose_error) => Err(ResourceError::DisposeFailed(format!(
                        "{budget_error}; cleanup also failed: {dispose_error}"
                    ))),
                };
            }
        } else if reservation > loaded.byte_size {
            inner.budget.release(reservation - loaded.byte_size)?;
        }

        let record = inner
            .records
            .get_mut(id)
            .ok_or_else(|| ResourceError::ResourceNotFound(id.to_owned()))?;
        record.data = Some(Arc::clone(&loaded.data));
        record.byte_size = loaded.byte_size;
        record.leases = 1;

        Ok(ResourceLease {
            id: id.to_owned(),
            data: loaded.data,
            pool: Arc::downgrade(&self.inner),
        })
    }

    pub fn unload(&self, id: &str) -> Result<(), ResourceError> {
        let mut inner = self.lock();
        unload_record(&mut inner, id)
    }

    pub fn unload_scope(&self, scope: &str) -> Result<(), ResourceError> {
        let mut inner = self.lock();
        let ids = inner
            .records
            .values()
            .filter(|record| record.descriptor.scope.as_deref() == Some(scope))
            .map(|record| record.descriptor.id.clone())
            .collect::<Vec<_>>();
        if let Some((id, count)) = ids.iter().find_map(|id| {
            inner
                .records
                .get(id)
                .filter(|record| record.leases > 0)
                .map(|record| (id.clone(), record.leases))
        }) {
            return Err(ResourceError::ActiveLeases { id, count });
        }
        for id in ids {
            unload_record(&mut inner, &id)?;
        }
        Ok(())
    }

    pub fn clear_all(&self) -> Result<(), ResourceError> {
        let mut inner = self.lock();
        if let Some((id, count)) = inner
            .records
            .iter()
            .find(|(_, record)| record.leases > 0)
            .map(|(id, record)| (id.clone(), record.leases))
        {
            return Err(ResourceError::ActiveLeases { id, count });
        }
        let ids = inner.records.keys().cloned().collect::<Vec<_>>();
        for id in ids {
            unload_record(&mut inner, &id)?;
        }
        inner.records.clear();
        Ok(())
    }

    pub fn used_bytes(&self) -> u64 {
        self.lock().budget.used_bytes()
    }

    pub fn available_bytes(&self) -> Option<u64> {
        self.lock().budget.available_bytes()
    }

    pub fn registered_count(&self) -> usize {
        self.lock().records.len()
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, PoolInner> {
        self.inner
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }
}

fn validate_descriptor(descriptor: &ResourceDescriptor) -> Result<(), ResourceError> {
    if descriptor.id.trim().is_empty() {
        return Err(ResourceError::EmptyId);
    }
    if descriptor.kind.trim().is_empty() {
        return Err(ResourceError::EmptyKind);
    }
    Ok(())
}

fn unload_record(inner: &mut PoolInner, id: &str) -> Result<(), ResourceError> {
    let (kind, data, byte_size, leases) = {
        let record = inner
            .records
            .get(id)
            .ok_or_else(|| ResourceError::ResourceNotFound(id.to_owned()))?;
        (
            record.descriptor.kind.clone(),
            record.data.clone(),
            record.byte_size,
            record.leases,
        )
    };

    if leases > 0 {
        return Err(ResourceError::ActiveLeases {
            id: id.to_owned(),
            count: leases,
        });
    }
    let Some(data) = data else {
        return Ok(());
    };
    let loader = inner
        .loaders
        .get(&kind)
        .ok_or_else(|| ResourceError::LoaderNotFound(kind.clone()))?;
    loader.dispose(data).map_err(ResourceError::DisposeFailed)?;
    inner.budget.release(byte_size)?;
    if let Some(record) = inner.records.get_mut(id) {
        record.data = None;
        record.byte_size = 0;
    }
    Ok(())
}

pub struct ResourceLease {
    id: String,
    data: ResourceData,
    pool: Weak<Mutex<PoolInner>>,
}

impl ResourceLease {
    pub fn id(&self) -> &str {
        &self.id
    }

    pub fn downcast_ref<T: Any>(&self) -> Option<&T> {
        self.data.downcast_ref::<T>()
    }
}

impl Drop for ResourceLease {
    fn drop(&mut self) {
        let Some(pool) = self.pool.upgrade() else {
            return;
        };
        let mut inner = pool
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if let Some(record) = inner.records.get_mut(&self.id) {
            record.leases = record.leases.saturating_sub(1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{LoadedResource, ResourceDescriptor, ResourceError, ResourceLoader, ResourcePool};
    use std::any::Any;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::{Arc, Barrier};
    use std::thread;
    use std::time::Duration;

    struct TextLoader {
        loads: AtomicUsize,
        disposals: AtomicUsize,
        load_barrier: Option<Arc<Barrier>>,
    }

    impl ResourceLoader for TextLoader {
        fn load(&self, _descriptor: &ResourceDescriptor) -> Result<LoadedResource, String> {
            self.loads.fetch_add(1, Ordering::SeqCst);
            if let Some(barrier) = &self.load_barrier {
                barrier.wait();
                thread::sleep(Duration::from_millis(10));
            }
            Ok(LoadedResource {
                data: Arc::new(String::from("asset")) as Arc<dyn Any + Send + Sync>,
                byte_size: 8,
            })
        }

        fn dispose(&self, _data: Arc<dyn Any + Send + Sync>) -> Result<(), String> {
            self.disposals.fetch_add(1, Ordering::SeqCst);
            Ok(())
        }
    }

    fn descriptor(id: &str, estimated_bytes: Option<u64>) -> ResourceDescriptor {
        ResourceDescriptor {
            id: id.into(),
            kind: "text".into(),
            source: format!("assets/{id}.txt"),
            estimated_bytes,
            scope: None,
        }
    }

    fn pool(max_bytes: Option<u64>, loader: Arc<TextLoader>) -> ResourcePool {
        let pool = ResourcePool::new(max_bytes);
        pool.register_loader(loader, "text").unwrap();
        pool
    }

    #[test]
    fn loads_once_for_concurrent_requests_and_releases_budget() {
        let barrier = Arc::new(Barrier::new(2));
        let loader = Arc::new(TextLoader {
            loads: AtomicUsize::new(0),
            disposals: AtomicUsize::new(0),
            load_barrier: Some(Arc::clone(&barrier)),
        });
        let pool = pool(None, Arc::clone(&loader));
        pool.register_descriptor(descriptor("shared", Some(8)))
            .unwrap();

        let first_pool = pool.clone();
        let first = thread::spawn(move || first_pool.acquire("shared").unwrap());
        barrier.wait();

        let second_pool = pool.clone();
        let second = thread::spawn(move || second_pool.acquire("shared").unwrap());
        let first_lease = first.join().unwrap();
        let second_lease = second.join().unwrap();

        assert_eq!(loader.loads.load(Ordering::SeqCst), 1);
        assert_eq!(first_lease.downcast_ref::<String>().unwrap(), "asset");
        assert_eq!(second_lease.downcast_ref::<String>().unwrap(), "asset");

        drop(first_lease);
        drop(second_lease);
        pool.unload("shared").unwrap();
        assert_eq!(pool.used_bytes(), 0);
        assert_eq!(loader.disposals.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn refuses_conflicting_descriptors_for_the_same_id() {
        let loader = Arc::new(TextLoader {
            loads: AtomicUsize::new(0),
            disposals: AtomicUsize::new(0),
            load_barrier: None,
        });
        let pool = pool(None, loader);
        pool.register_descriptor(descriptor("same", None)).unwrap();
        let mut conflicting = descriptor("same", None);
        conflicting.source = "different.txt".into();

        assert_eq!(
            pool.register_descriptor(conflicting),
            Err(ResourceError::DescriptorConflict("same".into()))
        );
    }

    #[test]
    fn rejects_resource_before_loading_when_estimate_exceeds_budget() {
        let loader = Arc::new(TextLoader {
            loads: AtomicUsize::new(0),
            disposals: AtomicUsize::new(0),
            load_barrier: None,
        });
        let pool = pool(Some(4), Arc::clone(&loader));
        pool.register_descriptor(descriptor("too-large", Some(8)))
            .unwrap();

        assert!(matches!(
            pool.acquire("too-large"),
            Err(ResourceError::Budget(_))
        ));
        assert_eq!(loader.loads.load(Ordering::SeqCst), 0);
        assert_eq!(pool.used_bytes(), 0);
    }

    #[test]
    fn clear_all_refuses_to_invalidate_live_leases() {
        let loader = Arc::new(TextLoader {
            loads: AtomicUsize::new(0),
            disposals: AtomicUsize::new(0),
            load_barrier: None,
        });
        let pool = pool(None, loader);
        pool.register_descriptor(descriptor("leased", Some(8)))
            .unwrap();
        let lease = pool.acquire("leased").unwrap();

        assert!(matches!(
            pool.clear_all(),
            Err(ResourceError::ActiveLeases { count: 1, .. })
        ));
        assert_eq!(pool.used_bytes(), 8);

        drop(lease);
        pool.clear_all().unwrap();
        assert_eq!(pool.used_bytes(), 0);
        assert_eq!(pool.registered_count(), 0);
    }
}
