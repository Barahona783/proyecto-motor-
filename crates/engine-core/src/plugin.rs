use libloading::Library;
use std::collections::HashMap;
use std::error::Error;
use std::ffi::{CStr, c_char, c_void};
use std::fmt::{Display, Formatter};
use std::mem::size_of;
use std::path::Path;
use std::ptr::NonNull;
use std::sync::Mutex;

pub const PLUGIN_ABI_VERSION: u32 = 1;

#[repr(C)]
pub struct EngineApi {
    pub struct_size: u32,
    pub abi_version: u32,
    pub engine_context: *mut c_void,
    pub log: Option<unsafe extern "C" fn(*mut c_void, u32, *const c_char)>,
}

#[repr(C)]
pub struct PluginDescriptor {
    pub struct_size: u32,
    pub abi_version: u32,
    pub plugin_id: *const c_char,
    pub on_load: Option<unsafe extern "C" fn(*const EngineApi) -> i32>,
    pub on_unload: Option<unsafe extern "C" fn()>,
}

type PluginEntryPoint = unsafe extern "C" fn() -> *const PluginDescriptor;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PluginError {
    LoadLibrary(String),
    MissingEntryPoint(String),
    NullDescriptor,
    InvalidDescriptor,
    AbiMismatch { expected: u32, found: u32 },
    InvalidPluginId(String),
    DuplicatePlugin(String),
    LoadRejected(String),
}

impl Display for PluginError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::LoadLibrary(error) => write!(formatter, "could not load plugin library: {error}"),
            Self::MissingEntryPoint(error) => {
                write!(formatter, "plugin entry point is missing: {error}")
            }
            Self::NullDescriptor => write!(formatter, "plugin returned a null descriptor"),
            Self::InvalidDescriptor => write!(formatter, "plugin descriptor is incomplete"),
            Self::AbiMismatch { expected, found } => {
                write!(
                    formatter,
                    "plugin ABI {found} is incompatible with host ABI {expected}"
                )
            }
            Self::InvalidPluginId(error) => write!(formatter, "plugin ID is invalid: {error}"),
            Self::DuplicatePlugin(id) => write!(formatter, "plugin {id:?} is already loaded"),
            Self::LoadRejected(id) => write!(formatter, "plugin {id:?} rejected the host API"),
        }
    }
}

impl Error for PluginError {}

struct LoadedPlugin {
    id: String,
    descriptor: NonNull<PluginDescriptor>,
    _library: Library,
}

impl Drop for LoadedPlugin {
    fn drop(&mut self) {
        // The descriptor and callback stay valid because the library is retained in this struct.
        if let Some(on_unload) = unsafe { self.descriptor.as_ref() }.on_unload {
            unsafe { on_unload() };
        }
    }
}

pub struct PluginManager {
    api: EngineApi,
    host_context: Box<HostContext>,
    plugins: HashMap<String, LoadedPlugin>,
    load_order: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PluginLog {
    pub level: u32,
    pub message: String,
}

struct HostContext {
    logs: Mutex<Vec<PluginLog>>,
}

impl Default for PluginManager {
    fn default() -> Self {
        Self::new()
    }
}

impl PluginManager {
    pub fn new() -> Self {
        let host_context = Box::new(HostContext {
            logs: Mutex::new(Vec::new()),
        });
        let context_ptr = (&*host_context as *const HostContext).cast_mut().cast();
        Self {
            api: EngineApi {
                struct_size: size_of::<EngineApi>() as u32,
                abi_version: PLUGIN_ABI_VERSION,
                engine_context: context_ptr,
                log: Some(host_log),
            },
            host_context,
            plugins: HashMap::new(),
            load_order: Vec::new(),
        }
    }

    pub fn load(&mut self, path: impl AsRef<Path>) -> Result<&str, PluginError> {
        let library = unsafe { Library::new(path.as_ref()) }
            .map_err(|error| PluginError::LoadLibrary(error.to_string()))?;
        let entry = unsafe { library.get::<PluginEntryPoint>(b"pm_plugin_entry\0") }
            .map_err(|error| PluginError::MissingEntryPoint(error.to_string()))?;
        let descriptor_ptr = unsafe { entry() };
        let descriptor =
            NonNull::new(descriptor_ptr.cast_mut()).ok_or(PluginError::NullDescriptor)?;
        let descriptor_ref = unsafe { descriptor.as_ref() };

        if descriptor_ref.struct_size < size_of::<PluginDescriptor>() as u32
            || descriptor_ref.plugin_id.is_null()
        {
            return Err(PluginError::InvalidDescriptor);
        }
        if descriptor_ref.abi_version != PLUGIN_ABI_VERSION {
            return Err(PluginError::AbiMismatch {
                expected: PLUGIN_ABI_VERSION,
                found: descriptor_ref.abi_version,
            });
        }

        let id = unsafe { CStr::from_ptr(descriptor_ref.plugin_id) }
            .to_str()
            .map_err(|error| PluginError::InvalidPluginId(error.to_string()))?
            .to_owned();
        if id.trim().is_empty() {
            return Err(PluginError::InvalidPluginId("ID cannot be empty".into()));
        }
        if self.plugins.contains_key(&id) {
            return Err(PluginError::DuplicatePlugin(id));
        }
        let on_load = descriptor_ref
            .on_load
            .ok_or(PluginError::InvalidDescriptor)?;
        let accepted = unsafe { on_load(&self.api) };
        if accepted == 0 {
            return Err(PluginError::LoadRejected(id));
        }

        self.load_order.push(id.clone());
        self.plugins.insert(
            id.clone(),
            LoadedPlugin {
                id: id.clone(),
                descriptor,
                _library: library,
            },
        );
        Ok(self.plugins.get(&id).expect("plugin inserted").id.as_str())
    }

    pub fn unload(&mut self, id: &str) -> bool {
        let removed = self.plugins.remove(id).is_some();
        if removed {
            self.load_order.retain(|loaded_id| loaded_id != id);
        }
        removed
    }

    pub fn unload_all(&mut self) {
        while let Some(id) = self.load_order.pop() {
            self.plugins.remove(&id);
        }
    }

    pub fn contains(&self, id: &str) -> bool {
        self.plugins.contains_key(id)
    }

    pub fn loaded_ids(&self) -> impl Iterator<Item = &str> {
        self.load_order.iter().map(String::as_str)
    }

    pub fn drain_logs(&self) -> Vec<PluginLog> {
        let mut logs = self
            .host_context
            .logs
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        std::mem::take(&mut *logs)
    }
}

impl Drop for PluginManager {
    fn drop(&mut self) {
        self.unload_all();
    }
}

unsafe extern "C" fn host_log(engine_context: *mut c_void, level: u32, message: *const c_char) {
    if engine_context.is_null() || message.is_null() {
        return;
    }
    // The host owns this context until all plugins have been unloaded.
    let context = unsafe { &*engine_context.cast::<HostContext>() };
    let message = unsafe { CStr::from_ptr(message) }
        .to_string_lossy()
        .into_owned();
    context
        .logs
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .push(PluginLog { level, message });
}

#[cfg(test)]
mod tests {
    use super::{PLUGIN_ABI_VERSION, PluginError, PluginManager};
    use std::process::Command;

    #[test]
    fn loads_and_unloads_the_cpp_sample_plugin() {
        if !cfg!(target_os = "linux") {
            return;
        }

        let manifest_dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let sdk_dir = manifest_dir.join("../../cpp-sdk");
        let output = std::env::temp_dir().join(format!(
            "proyecto-motor-hello-plugin-{}.so",
            std::process::id()
        ));
        let status = Command::new("g++")
            .arg("-shared")
            .arg("-fPIC")
            .arg("-std=c++17")
            .arg("-I")
            .arg(sdk_dir.join("include"))
            .arg(sdk_dir.join("examples/hello_plugin.cpp"))
            .arg("-o")
            .arg(&output)
            .status()
            .expect("g++ is required to build the plugin integration fixture");
        assert!(status.success());

        let mut manager = PluginManager::new();
        assert_eq!(manager.load(&output).unwrap(), "hello-plugin");
        assert_eq!(
            manager.loaded_ids().collect::<Vec<_>>(),
            vec!["hello-plugin"]
        );
        assert!(manager.contains("hello-plugin"));
        assert_eq!(
            manager.drain_logs(),
            vec![super::PluginLog {
                level: 1,
                message: "Hello from a C++ plugin".into(),
            }]
        );
        assert!(manager.unload("hello-plugin"));
        assert!(!manager.contains("hello-plugin"));
        std::fs::remove_file(output).unwrap();
    }

    #[test]
    fn host_abi_version_is_explicit_and_stable() {
        assert_eq!(PLUGIN_ABI_VERSION, 1);
        let mismatch = PluginError::AbiMismatch {
            expected: 1,
            found: 2,
        };
        assert!(mismatch.to_string().contains("incompatible"));
    }
}
