use crate::event_bus::EventBus;
use crate::game_loop::{FrameTiming, GameLoop, GameLoopConfig, GameLoopError};
use crate::plugin::{PluginError, PluginManager};
use crate::resource::{ResourceError, ResourcePool};
use crate::scene::{SceneManager, SceneTransitionError};
use serde_json::json;
use std::cell::RefCell;
use std::error::Error;
use std::fmt::{Display, Formatter};
use std::path::Path;

pub struct EngineRuntime {
    pub resources: ResourcePool,
    pub scenes: SceneManager,
    pub plugins: PluginManager,
    pub events: EventBus,
    game_loop: GameLoop,
    running: bool,
}

#[derive(Debug)]
pub enum RuntimeError {
    GameLoop(GameLoopError),
    Resource(ResourceError),
}

impl Display for RuntimeError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::GameLoop(error) => Display::fmt(error, formatter),
            Self::Resource(error) => Display::fmt(error, formatter),
        }
    }
}

impl Error for RuntimeError {}

impl From<GameLoopError> for RuntimeError {
    fn from(error: GameLoopError) -> Self {
        Self::GameLoop(error)
    }
}

impl From<ResourceError> for RuntimeError {
    fn from(error: ResourceError) -> Self {
        Self::Resource(error)
    }
}

impl EngineRuntime {
    pub fn new(
        memory_limit_bytes: Option<u64>,
        loop_config: GameLoopConfig,
    ) -> Result<Self, RuntimeError> {
        let resources = ResourcePool::new(memory_limit_bytes);
        Ok(Self {
            scenes: SceneManager::new(resources.clone()),
            resources,
            plugins: PluginManager::new(),
            events: EventBus::default(),
            game_loop: GameLoop::new(loop_config)?,
            running: false,
        })
    }

    pub fn tick(
        &mut self,
        raw_delta_seconds: f64,
        mut fixed_update: impl FnMut(f64),
        mut update: impl FnMut(f64),
    ) -> Result<FrameTiming, RuntimeError> {
        let scenes = RefCell::new(&mut self.scenes);
        let timing = self.game_loop.advance(
            raw_delta_seconds,
            |delta| {
                scenes.borrow_mut().fixed_update(delta);
                fixed_update(delta);
            },
            |delta| {
                scenes.borrow_mut().update(delta);
                update(delta);
            },
        )?;
        self.events.emit(
            "kernel:frame",
            &json!({
                "deltaSeconds": timing.delta_seconds,
                "elapsedSeconds": timing.elapsed_seconds,
                "fixedSteps": timing.fixed_steps,
                "droppedSeconds": timing.dropped_seconds
            }),
        );
        Ok(timing)
    }

    pub fn set_scene_json(&mut self, json_text: &str) -> Result<(), SceneTransitionError> {
        let previous_scene = self
            .scenes
            .active()
            .map(|scene| scene.blueprint.scene_id.clone());
        let result = self.scenes.replace_from_json(json_text);
        let active_scene = self
            .scenes
            .active()
            .map(|scene| scene.blueprint.scene_id.clone());
        if previous_scene != active_scene {
            if let Some(scene_id) = previous_scene {
                self.events
                    .emit("scene:exited", &json!({ "sceneId": scene_id }));
            }
            if let Some(scene_id) = active_scene {
                self.events
                    .emit("scene:entered", &json!({ "sceneId": scene_id }));
            }
        }
        result
    }

    pub fn load_plugin(&mut self, path: impl AsRef<Path>) -> Result<&str, PluginError> {
        let id = self.plugins.load(path)?;
        self.events
            .emit("plugin:installed", &json!({ "id": id, "abiVersion": 1 }));
        Ok(id)
    }

    pub fn unload_plugin(&mut self, id: &str) -> bool {
        let removed = self.plugins.unload(id);
        if removed {
            self.events.emit("plugin:uninstalled", &json!({ "id": id }));
        }
        removed
    }

    pub fn start(&mut self) {
        if self.running {
            return;
        }
        self.running = true;
        self.events.emit("kernel:started", &json!({}));
    }

    pub fn stop(&mut self) {
        if !self.running {
            return;
        }
        self.running = false;
        self.events.emit("kernel:stopped", &json!({}));
    }

    pub fn is_running(&self) -> bool {
        self.running
    }

    pub fn shutdown(&mut self) -> Result<(), ResourceError> {
        self.stop();
        self.plugins.unload_all();
        let result = self.scenes.shutdown();
        self.events.clear();
        result
    }
}

#[cfg(test)]
mod tests {
    use super::EngineRuntime;
    use crate::game_loop::GameLoopConfig;
    use crate::world::{World, WorldSystem};
    use serde_json::json;
    use std::sync::{Arc, Mutex};

    const SCENE: &str = r#"{
      "schemaVersion": 1, "sceneId": "one",
      "requiredAssets": [], "zones": [], "entities": []
    }"#;
    const SECOND_SCENE: &str = r#"{
      "schemaVersion": 1, "sceneId": "two",
      "requiredAssets": [], "zones": [], "entities": []
    }"#;

    struct RecordingSystem(Arc<Mutex<Vec<&'static str>>>);

    impl WorldSystem for RecordingSystem {
        fn id(&self) -> &str {
            "recording"
        }

        fn on_init(&mut self, _world: &mut World) {
            self.0.lock().unwrap().push("init");
        }

        fn fixed_update(&mut self, _world: &mut World, _delta: f64) {
            self.0.lock().unwrap().push("fixed");
        }

        fn update(&mut self, _world: &mut World, _delta: f64) {
            self.0.lock().unwrap().push("update");
        }

        fn on_destroy(&mut self, _world: &mut World) {
            self.0.lock().unwrap().push("destroy");
        }
    }

    #[test]
    fn emits_scene_and_frame_events_from_runtime() {
        let mut runtime = EngineRuntime::new(Some(64), GameLoopConfig::default()).unwrap();
        let events = Arc::new(Mutex::new(Vec::new()));
        let entered = Arc::clone(&events);
        let _subscription = runtime.events.subscribe("scene:entered", move |payload| {
            entered.lock().unwrap().push(payload.clone());
        });
        runtime.set_scene_json(SCENE).unwrap();
        let timing = runtime.tick(0.02, |_| {}, |_| {}).unwrap();

        assert_eq!(timing.fixed_steps, 1);
        assert_eq!(
            events.lock().unwrap().as_slice(),
            &[json!({"sceneId":"one"})]
        );
    }

    #[test]
    fn runs_and_tears_down_scene_systems_on_transition() {
        let mut runtime = EngineRuntime::new(Some(64), GameLoopConfig::default()).unwrap();
        let calls = Arc::new(Mutex::new(Vec::new()));
        runtime.set_scene_json(SCENE).unwrap();
        runtime
            .scenes
            .active_mut()
            .unwrap()
            .add_system(Box::new(RecordingSystem(Arc::clone(&calls))))
            .unwrap();
        runtime.tick(0.02, |_| {}, |_| {}).unwrap();
        runtime.set_scene_json(SECOND_SCENE).unwrap();

        assert_eq!(
            calls.lock().unwrap().as_slice(),
            &["init", "fixed", "update", "destroy"]
        );
    }
}
