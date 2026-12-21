use serde_json::Value;
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, Weak};

type Listener = Arc<dyn Fn(&Value) + Send + Sync>;

#[derive(Default)]
struct EventBusInner {
    next_id: u64,
    listeners: BTreeMap<String, BTreeMap<u64, Listener>>,
}

#[derive(Clone, Default)]
pub struct EventBus {
    inner: Arc<Mutex<EventBusInner>>,
}

impl EventBus {
    pub fn subscribe(
        &self,
        event: impl Into<String>,
        listener: impl Fn(&Value) + Send + Sync + 'static,
    ) -> EventSubscription {
        let event = event.into();
        let mut inner = self.lock();
        let id = inner.next_id;
        inner.next_id = inner.next_id.wrapping_add(1);
        inner
            .listeners
            .entry(event.clone())
            .or_default()
            .insert(id, Arc::new(listener));
        EventSubscription {
            event,
            id,
            bus: Arc::downgrade(&self.inner),
        }
    }

    pub fn emit(&self, event: &str, payload: &Value) {
        let listeners = self
            .lock()
            .listeners
            .get(event)
            .map(|listeners| listeners.values().cloned().collect::<Vec<_>>())
            .unwrap_or_default();
        for listener in listeners {
            listener(payload);
        }
    }

    pub fn listener_count(&self, event: &str) -> usize {
        self.lock().listeners.get(event).map_or(0, BTreeMap::len)
    }

    pub fn clear(&self) {
        self.lock().listeners.clear();
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, EventBusInner> {
        self.inner
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }
}

pub struct EventSubscription {
    event: String,
    id: u64,
    bus: Weak<Mutex<EventBusInner>>,
}

impl Drop for EventSubscription {
    fn drop(&mut self) {
        let Some(bus) = self.bus.upgrade() else {
            return;
        };
        let mut inner = bus
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if let Some(listeners) = inner.listeners.get_mut(&self.event) {
            listeners.remove(&self.id);
            if listeners.is_empty() {
                inner.listeners.remove(&self.event);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::EventBus;
    use serde_json::json;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};

    #[test]
    fn subscriptions_are_removed_and_emit_uses_a_stable_snapshot() {
        let bus = EventBus::default();
        let calls = Arc::new(AtomicUsize::new(0));
        let calls_for_listener = Arc::clone(&calls);
        let subscription = bus.subscribe("tick", move |_| {
            calls_for_listener.fetch_add(1, Ordering::SeqCst);
        });

        bus.emit("tick", &json!({"delta": 0.016}));
        assert_eq!(calls.load(Ordering::SeqCst), 1);
        assert_eq!(bus.listener_count("tick"), 1);
        drop(subscription);
        bus.emit("tick", &json!({}));
        assert_eq!(calls.load(Ordering::SeqCst), 1);
        assert_eq!(bus.listener_count("tick"), 0);
    }
}
