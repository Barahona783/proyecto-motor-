use crate::resource::{ResourceDescriptor, ResourceError, ResourceLease, ResourcePool};
use crate::world::{Entity, World, WorldError, WorldSystem, WorldZone};
use jsonschema::Validator;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::error::Error;
use std::fmt::{Display, Formatter};

const SCENE_SCHEMA: &str = include_str!("../../../schemas/scene-v1.schema.json");
const PROJECT_SCHEMA: &str = include_str!("../../../schemas/project-v1.schema.json");

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SceneBlueprint {
    pub schema_version: u32,
    pub scene_id: String,
    #[serde(default)]
    pub required_assets: Vec<ResourceDescriptor>,
    #[serde(default)]
    pub zones: Vec<WorldZone>,
    #[serde(default)]
    pub entities: Vec<Entity>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ProjectDefinition {
    pub schema_version: u32,
    pub project_id: String,
    pub display_name: String,
    pub engine_version: String,
    pub entry_scene: String,
    #[serde(default)]
    pub scenes: Vec<String>,
    #[serde(default)]
    pub metadata: BTreeMap<String, Value>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DataError {
    InvalidJson(String),
    InvalidSchema(String),
    UnsupportedVersion(u32),
    EmptyId(&'static str),
    DuplicateId { kind: &'static str, id: String },
    MissingEntryScene(String),
    Serialization(String),
}

impl Display for DataError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidJson(error) => write!(formatter, "invalid JSON: {error}"),
            Self::InvalidSchema(error) => write!(formatter, "schema validation failed: {error}"),
            Self::UnsupportedVersion(version) => {
                write!(formatter, "unsupported data schema version {version}")
            }
            Self::EmptyId(kind) => write!(formatter, "{kind} ID cannot be empty"),
            Self::DuplicateId { kind, id } => {
                write!(formatter, "duplicate {kind} ID {id:?}")
            }
            Self::MissingEntryScene(id) => {
                write!(formatter, "entry scene {id:?} is not listed in the project")
            }
            Self::Serialization(error) => write!(formatter, "could not serialize data: {error}"),
        }
    }
}

impl Error for DataError {}

impl SceneBlueprint {
    pub fn from_json(json: &str) -> Result<Self, DataError> {
        let value: Value = serde_json::from_str(json)
            .map_err(|error| DataError::InvalidJson(error.to_string()))?;
        check_version(&value)?;
        validate_schema(&value, SCENE_SCHEMA)?;
        let blueprint: Self = serde_json::from_value(value)
            .map_err(|error| DataError::InvalidJson(error.to_string()))?;
        blueprint.validate_domain()?;
        Ok(blueprint)
    }

    pub fn to_json(&self) -> Result<String, DataError> {
        self.validate_domain()?;
        serde_json::to_string_pretty(self)
            .map_err(|error| DataError::Serialization(error.to_string()))
    }

    pub fn validate_domain(&self) -> Result<(), DataError> {
        if self.schema_version != 1 {
            return Err(DataError::UnsupportedVersion(self.schema_version));
        }
        require_id(&self.scene_id, "scene")?;
        ensure_unique(
            self.required_assets.iter().map(|asset| asset.id.as_str()),
            "asset",
        )?;
        ensure_unique(self.zones.iter().map(|zone| zone.id.as_str()), "zone")?;
        ensure_unique(
            self.entities.iter().map(|entity| entity.uid.as_str()),
            "entity",
        )?;
        for asset in &self.required_assets {
            require_id(&asset.id, "asset")?;
            require_id(&asset.kind, "asset kind")?;
            require_id(&asset.source, "asset source")?;
        }
        for entity in &self.entities {
            require_id(&entity.uid, "entity")?;
        }
        for zone in &self.zones {
            require_id(&zone.id, "zone")?;
            if !zone.width.is_finite()
                || !zone.height.is_finite()
                || zone.width <= 0.0
                || zone.height <= 0.0
            {
                return Err(DataError::InvalidSchema(format!(
                    "zone {:?} must have finite positive dimensions",
                    zone.id
                )));
            }
        }
        Ok(())
    }
}

impl ProjectDefinition {
    pub fn from_json(json: &str) -> Result<Self, DataError> {
        let value: Value = serde_json::from_str(json)
            .map_err(|error| DataError::InvalidJson(error.to_string()))?;
        check_version(&value)?;
        validate_schema(&value, PROJECT_SCHEMA)?;
        let project: Self = serde_json::from_value(value)
            .map_err(|error| DataError::InvalidJson(error.to_string()))?;
        project.validate_domain()?;
        Ok(project)
    }

    pub fn to_json(&self) -> Result<String, DataError> {
        self.validate_domain()?;
        serde_json::to_string_pretty(self)
            .map_err(|error| DataError::Serialization(error.to_string()))
    }

    pub fn validate_domain(&self) -> Result<(), DataError> {
        if self.schema_version != 1 {
            return Err(DataError::UnsupportedVersion(self.schema_version));
        }
        require_id(&self.project_id, "project")?;
        require_id(&self.display_name, "display name")?;
        require_id(&self.engine_version, "engine version")?;
        require_id(&self.entry_scene, "entry scene")?;
        ensure_unique(self.scenes.iter().map(String::as_str), "scene")?;
        if !self.scenes.iter().any(|scene| scene == &self.entry_scene) {
            return Err(DataError::MissingEntryScene(self.entry_scene.clone()));
        }
        Ok(())
    }
}

fn validate_schema(value: &Value, schema_json: &str) -> Result<(), DataError> {
    let schema: Value = serde_json::from_str(schema_json)
        .map_err(|error| DataError::InvalidSchema(error.to_string()))?;
    let validator: Validator = jsonschema::validator_for(&schema)
        .map_err(|error| DataError::InvalidSchema(error.to_string()))?;
    let errors = validator
        .iter_errors(value)
        .map(|error| format!("{}: {}", error.instance_path(), error))
        .collect::<Vec<_>>();
    if errors.is_empty() {
        Ok(())
    } else {
        Err(DataError::InvalidSchema(errors.join("; ")))
    }
}

fn check_version(value: &Value) -> Result<(), DataError> {
    if let Some(version) = value
        .get("schemaVersion")
        .and_then(Value::as_u64)
        .and_then(|version| u32::try_from(version).ok())
        && version != 1
    {
        return Err(DataError::UnsupportedVersion(version));
    }
    Ok(())
}

fn require_id(value: &str, kind: &'static str) -> Result<(), DataError> {
    if value.trim().is_empty() {
        Err(DataError::EmptyId(kind))
    } else {
        Ok(())
    }
}

fn ensure_unique<'a>(
    ids: impl Iterator<Item = &'a str>,
    kind: &'static str,
) -> Result<(), DataError> {
    let mut seen = BTreeSet::new();
    for id in ids {
        if !seen.insert(id) {
            return Err(DataError::DuplicateId {
                kind,
                id: id.to_owned(),
            });
        }
    }
    Ok(())
}

#[derive(Debug)]
pub enum SceneLoadError {
    Data(DataError),
    Resource(ResourceError),
    World(WorldError),
    Rollback {
        original: Box<SceneLoadError>,
        cleanup: ResourceError,
    },
}

impl Display for SceneLoadError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Data(error) => Display::fmt(error, formatter),
            Self::Resource(error) => Display::fmt(error, formatter),
            Self::World(error) => Display::fmt(error, formatter),
            Self::Rollback { original, cleanup } => {
                write!(formatter, "{original}; rollback also failed: {cleanup}")
            }
        }
    }
}

impl Error for SceneLoadError {}

impl From<DataError> for SceneLoadError {
    fn from(error: DataError) -> Self {
        Self::Data(error)
    }
}

impl From<ResourceError> for SceneLoadError {
    fn from(error: ResourceError) -> Self {
        Self::Resource(error)
    }
}

impl From<WorldError> for SceneLoadError {
    fn from(error: WorldError) -> Self {
        Self::World(error)
    }
}

pub struct SceneInstance {
    pub blueprint: SceneBlueprint,
    pub world: World,
    asset_leases: Vec<ResourceLease>,
    systems: Vec<Box<dyn WorldSystem>>,
    active: bool,
}

impl SceneInstance {
    pub fn asset_count(&self) -> usize {
        self.asset_leases.len()
    }

    pub fn add_system(&mut self, system: Box<dyn WorldSystem>) -> Result<(), WorldError> {
        let id = system.id().to_owned();
        if id.trim().is_empty() {
            return Err(WorldError::EmptySystemId);
        }
        if self.systems.iter().any(|existing| existing.id() == id) {
            return Err(WorldError::DuplicateSystemId(id));
        }
        self.systems.push(system);
        self.systems.sort_by_key(|system| system.priority());
        if self.active
            && let Some(system) = self.systems.iter_mut().find(|system| system.id() == id)
        {
            system.on_init(&mut self.world);
        }
        Ok(())
    }

    pub fn remove_system(&mut self, id: &str) -> bool {
        let Some(index) = self.systems.iter().position(|system| system.id() == id) else {
            return false;
        };
        let mut removed = self.systems.remove(index);
        if self.active {
            removed.on_destroy(&mut self.world);
        }
        true
    }

    fn activate(&mut self) {
        if self.active {
            return;
        }
        self.active = true;
        for system in &mut self.systems {
            system.on_init(&mut self.world);
        }
    }

    fn deactivate(&mut self) {
        if !self.active {
            return;
        }
        self.active = false;
        for system in self.systems.iter_mut().rev() {
            system.on_destroy(&mut self.world);
        }
    }

    fn fixed_update(&mut self, fixed_delta_seconds: f64) {
        if self.active {
            for system in &mut self.systems {
                system.fixed_update(&mut self.world, fixed_delta_seconds);
            }
        }
    }

    fn update(&mut self, delta_seconds: f64) {
        if self.active {
            for system in &mut self.systems {
                system.update(&mut self.world, delta_seconds);
            }
        }
    }
}

pub struct SceneLoader {
    resources: ResourcePool,
}

impl SceneLoader {
    pub fn new(resources: ResourcePool) -> Self {
        Self { resources }
    }

    pub fn load_json(&self, json: &str) -> Result<SceneInstance, SceneLoadError> {
        let blueprint = SceneBlueprint::from_json(json)?;
        let mut world = World::default();
        for zone in blueprint.zones.iter().cloned() {
            world.add_zone(zone)?;
        }
        for entity in blueprint.entities.iter().cloned() {
            world.spawn(entity)?;
        }

        let scope = blueprint.scene_id.clone();
        let mut asset_leases = Vec::with_capacity(blueprint.required_assets.len());
        for descriptor in &blueprint.required_assets {
            let mut scoped = descriptor.clone();
            scoped.id = format!("{scope}::{}", descriptor.id);
            scoped.scope = Some(scope.clone());
            if let Err(error) = self.resources.register_descriptor(scoped.clone()) {
                return self.rollback(scope, asset_leases, error.into());
            }
            match self.resources.acquire(&scoped.id) {
                Ok(lease) => asset_leases.push(lease),
                Err(error) => return self.rollback(scope, asset_leases, error.into()),
            }
        }

        Ok(SceneInstance {
            blueprint,
            world,
            asset_leases,
            systems: Vec::new(),
            active: false,
        })
    }

    fn rollback(
        &self,
        scope: String,
        leases: Vec<ResourceLease>,
        original: SceneLoadError,
    ) -> Result<SceneInstance, SceneLoadError> {
        drop(leases);
        match self.resources.unload_scope(&scope) {
            Ok(()) => Err(original),
            Err(cleanup) => Err(SceneLoadError::Rollback {
                original: Box::new(original),
                cleanup,
            }),
        }
    }
}

#[derive(Debug)]
pub enum SceneTransitionError {
    Load(SceneLoadError),
    Cleanup {
        active_scene_id: String,
        error: ResourceError,
    },
}

impl Display for SceneTransitionError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Load(error) => write!(formatter, "scene transition aborted: {error}"),
            Self::Cleanup {
                active_scene_id,
                error,
            } => write!(
                formatter,
                "scene {active_scene_id:?} is active, but previous scene cleanup failed: {error}"
            ),
        }
    }
}

impl Error for SceneTransitionError {}

pub struct SceneManager {
    loader: SceneLoader,
    resources: ResourcePool,
    active: Option<SceneInstance>,
}

impl SceneManager {
    pub fn new(resources: ResourcePool) -> Self {
        Self {
            loader: SceneLoader::new(resources.clone()),
            resources,
            active: None,
        }
    }

    pub fn active(&self) -> Option<&SceneInstance> {
        self.active.as_ref()
    }

    pub fn active_mut(&mut self) -> Option<&mut SceneInstance> {
        self.active.as_mut()
    }

    pub fn replace_from_json(&mut self, json: &str) -> Result<(), SceneTransitionError> {
        let mut next = self
            .loader
            .load_json(json)
            .map_err(SceneTransitionError::Load)?;
        let next_id = next.blueprint.scene_id.clone();
        if let Some(previous) = self.active.as_mut() {
            previous.deactivate();
        }
        next.activate();
        let previous = self.active.replace(next);
        if let Some(previous) = previous {
            let previous_id = previous.blueprint.scene_id.clone();
            drop(previous);
            if previous_id != next_id {
                self.resources.unload_scope(&previous_id).map_err(|error| {
                    SceneTransitionError::Cleanup {
                        active_scene_id: next_id,
                        error,
                    }
                })?;
            }
        }
        Ok(())
    }

    pub fn fixed_update(&mut self, fixed_delta_seconds: f64) {
        if let Some(scene) = self.active.as_mut() {
            scene.fixed_update(fixed_delta_seconds);
        }
    }

    pub fn update(&mut self, delta_seconds: f64) {
        if let Some(scene) = self.active.as_mut() {
            scene.update(delta_seconds);
        }
    }

    pub fn shutdown(&mut self) -> Result<(), ResourceError> {
        if let Some(mut scene) = self.active.take() {
            scene.deactivate();
            drop(scene);
        }
        self.resources.clear_all()
    }
}

#[cfg(test)]
mod tests {
    use super::{DataError, ProjectDefinition, SceneBlueprint, SceneManager};
    use crate::resource::{LoadedResource, ResourceDescriptor, ResourceLoader, ResourcePool};
    use std::any::Any;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};

    const VALID_SCENE: &str = r#"{
      "schemaVersion": 1,
      "sceneId": "start",
      "requiredAssets": [],
      "zones": [{
        "id": "spawn", "label": "Spawn", "x": 0, "y": 0,
        "width": 20, "height": 20, "metadata": {"team": "blue"}
      }],
      "entities": [{
        "uid": "player-uid", "name": "Player", "tags": ["player"],
        "components": {"Transform": {"x": 1, "y": 2}}
      }]
    }"#;

    struct ByteLoader {
        loads: AtomicUsize,
        disposals: AtomicUsize,
    }

    impl ResourceLoader for ByteLoader {
        fn load(&self, _descriptor: &ResourceDescriptor) -> Result<LoadedResource, String> {
            self.loads.fetch_add(1, Ordering::SeqCst);
            Ok(LoadedResource {
                data: Arc::new(vec![1_u8; 8]) as Arc<dyn Any + Send + Sync>,
                byte_size: 8,
            })
        }

        fn dispose(&self, _data: Arc<dyn Any + Send + Sync>) -> Result<(), String> {
            self.disposals.fetch_add(1, Ordering::SeqCst);
            Ok(())
        }
    }

    fn pool(loader: Arc<ByteLoader>) -> ResourcePool {
        let resources = ResourcePool::new(Some(64));
        resources.register_loader(loader, "image").unwrap();
        resources
    }

    #[test]
    fn parses_and_round_trips_scene_ids_zones_and_components() {
        let blueprint = SceneBlueprint::from_json(VALID_SCENE).unwrap();
        let serialized = blueprint.to_json().unwrap();
        let round_trip = SceneBlueprint::from_json(&serialized).unwrap();

        assert_eq!(round_trip.scene_id, "start");
        assert_eq!(round_trip.entities[0].uid, "player-uid");
        assert_eq!(round_trip.zones[0].id, "spawn");
        assert_eq!(round_trip.entities[0].components["Transform"]["x"], 1);
    }

    #[test]
    fn optional_asset_fields_round_trip_without_nulls() {
        let json = VALID_SCENE.replace(
            "\"requiredAssets\": []",
            r#""requiredAssets": [{"id":"atlas","kind":"image","source":"atlas.bin"}]"#,
        );
        let blueprint = SceneBlueprint::from_json(&json).unwrap();
        let serialized = blueprint.to_json().unwrap();

        assert!(!serialized.contains("\"estimatedBytes\": null"));
        assert_eq!(SceneBlueprint::from_json(&serialized).unwrap(), blueprint);
    }

    #[test]
    fn reports_schema_and_domain_errors() {
        assert!(matches!(
            SceneBlueprint::from_json(r#"{"schemaVersion":1,"sceneId":"bad"}"#),
            Err(DataError::InvalidSchema(_))
        ));

        let mut duplicate_value: serde_json::Value = serde_json::from_str(VALID_SCENE).unwrap();
        let duplicate = duplicate_value["entities"][0].clone();
        duplicate_value["entities"]
            .as_array_mut()
            .unwrap()
            .push(duplicate);
        let duplicate_entities = serde_json::to_string(&duplicate_value).unwrap();
        assert!(matches!(
            SceneBlueprint::from_json(&duplicate_entities),
            Err(DataError::DuplicateId { kind: "entity", .. })
        ));

        let unsupported = VALID_SCENE.replace("\"schemaVersion\": 1", "\"schemaVersion\": 2");
        assert!(matches!(
            SceneBlueprint::from_json(&unsupported),
            Err(DataError::UnsupportedVersion(2))
        ));
    }

    #[test]
    fn validates_project_entry_scene() {
        let json = r#"{
          "schemaVersion": 1, "projectId": "demo", "displayName": "Demo",
          "engineVersion": "0.1.0", "entryScene": "start", "scenes": ["start"]
        }"#;
        let project = ProjectDefinition::from_json(json).unwrap();
        assert_eq!(
            ProjectDefinition::from_json(&project.to_json().unwrap()).unwrap(),
            project
        );
    }

    #[test]
    fn scene_transition_rolls_back_failed_load_and_releases_old_scope() {
        let loader = Arc::new(ByteLoader {
            loads: AtomicUsize::new(0),
            disposals: AtomicUsize::new(0),
        });
        let resources = pool(Arc::clone(&loader));
        let mut manager = SceneManager::new(resources.clone());

        let first = VALID_SCENE.replace(
            "\"requiredAssets\": []",
            r#""requiredAssets": [{"id":"atlas","kind":"image","source":"atlas.bin","estimatedBytes":8}]"#,
        );
        manager.replace_from_json(&first).unwrap();
        assert_eq!(resources.used_bytes(), 8);

        let invalid = r#"{"schemaVersion": 1, "sceneId": "invalid"}"#;
        assert!(manager.replace_from_json(invalid).is_err());
        assert_eq!(manager.active().unwrap().blueprint.scene_id, "start");

        let second = VALID_SCENE
            .replace("\"sceneId\": \"start\"", "\"sceneId\": \"second\"")
            .replace(
                "\"requiredAssets\": []",
                r#""requiredAssets": [{"id":"atlas","kind":"image","source":"atlas.bin","estimatedBytes":8}]"#,
            );
        manager.replace_from_json(&second).unwrap();
        assert_eq!(manager.active().unwrap().blueprint.scene_id, "second");
        assert_eq!(resources.used_bytes(), 8);
        assert_eq!(loader.disposals.load(Ordering::SeqCst), 1);

        manager.shutdown().unwrap();
        assert_eq!(resources.used_bytes(), 0);
        assert_eq!(loader.disposals.load(Ordering::SeqCst), 2);
    }
}
