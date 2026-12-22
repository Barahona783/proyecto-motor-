use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::error::Error;
use std::fmt::{Display, Formatter};

pub type ComponentData = BTreeMap<String, Value>;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Entity {
    pub uid: String,
    pub name: String,
    #[serde(default)]
    pub tags: BTreeSet<String>,
    #[serde(default)]
    pub components: BTreeMap<String, ComponentData>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct WorldZone {
    pub id: String,
    pub label: String,
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
    #[serde(default)]
    pub metadata: Map<String, Value>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WorldError {
    EmptyEntityId,
    DuplicateEntityId(String),
    EntityNotFound(String),
    EmptyComponentKey,
    EmptyZoneId,
    DuplicateZoneId(String),
    EmptySystemId,
    DuplicateSystemId(String),
}

impl Display for WorldError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::EmptyEntityId => write!(formatter, "entity ID cannot be empty"),
            Self::DuplicateEntityId(id) => write!(formatter, "entity ID {id:?} already exists"),
            Self::EntityNotFound(id) => write!(formatter, "entity {id:?} does not exist"),
            Self::EmptyComponentKey => write!(formatter, "component key cannot be empty"),
            Self::EmptyZoneId => write!(formatter, "zone ID cannot be empty"),
            Self::DuplicateZoneId(id) => write!(formatter, "zone ID {id:?} already exists"),
            Self::EmptySystemId => write!(formatter, "system ID cannot be empty"),
            Self::DuplicateSystemId(id) => write!(formatter, "system ID {id:?} already exists"),
        }
    }
}

impl Error for WorldError {}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct World {
    entities: BTreeMap<String, Entity>,
    zones: BTreeMap<String, WorldZone>,
}

pub trait WorldSystem: Send {
    fn id(&self) -> &str;

    fn priority(&self) -> i32 {
        0
    }

    fn on_init(&mut self, _world: &mut World) {}

    fn fixed_update(&mut self, _world: &mut World, _fixed_delta_seconds: f64) {}

    fn update(&mut self, _world: &mut World, _delta_seconds: f64) {}

    fn on_destroy(&mut self, _world: &mut World) {}
}

impl World {
    pub fn spawn(&mut self, entity: Entity) -> Result<(), WorldError> {
        if entity.uid.trim().is_empty() {
            return Err(WorldError::EmptyEntityId);
        }
        if self.entities.contains_key(&entity.uid) {
            return Err(WorldError::DuplicateEntityId(entity.uid));
        }
        self.entities.insert(entity.uid.clone(), entity);
        Ok(())
    }

    pub fn despawn(&mut self, uid: &str) -> Option<Entity> {
        self.entities.remove(uid)
    }

    pub fn entity(&self, uid: &str) -> Option<&Entity> {
        self.entities.get(uid)
    }

    pub fn entity_mut(&mut self, uid: &str) -> Option<&mut Entity> {
        self.entities.get_mut(uid)
    }

    pub fn entities(&self) -> impl Iterator<Item = &Entity> {
        self.entities.values()
    }

    pub fn add_component(
        &mut self,
        uid: &str,
        key: impl Into<String>,
        data: ComponentData,
    ) -> Result<(), WorldError> {
        let key = key.into();
        if key.trim().is_empty() {
            return Err(WorldError::EmptyComponentKey);
        }
        let entity = self
            .entities
            .get_mut(uid)
            .ok_or_else(|| WorldError::EntityNotFound(uid.to_owned()))?;
        entity.components.insert(key, data);
        Ok(())
    }

    pub fn entities_with_components<'a>(
        &'a self,
        required: &'a [String],
    ) -> impl Iterator<Item = &'a Entity> + 'a {
        self.entities.values().filter(move |entity| {
            required
                .iter()
                .all(|component| entity.components.contains_key(component))
        })
    }

    pub fn add_zone(&mut self, zone: WorldZone) -> Result<(), WorldError> {
        if zone.id.trim().is_empty() {
            return Err(WorldError::EmptyZoneId);
        }
        if self.zones.contains_key(&zone.id) {
            return Err(WorldError::DuplicateZoneId(zone.id));
        }
        self.zones.insert(zone.id.clone(), zone);
        Ok(())
    }

    pub fn zones(&self) -> impl Iterator<Item = &WorldZone> {
        self.zones.values()
    }
}

#[cfg(test)]
mod tests {
    use super::{ComponentData, Entity, World, WorldError, WorldZone};
    use serde_json::json;
    use std::collections::{BTreeMap, BTreeSet};

    fn entity(uid: &str, components: &[&str]) -> Entity {
        Entity {
            uid: uid.into(),
            name: uid.into(),
            tags: BTreeSet::new(),
            components: components
                .iter()
                .map(|name| {
                    (
                        (*name).to_owned(),
                        BTreeMap::from([("enabled".into(), json!(true))]),
                    )
                })
                .collect(),
        }
    }

    #[test]
    fn rejects_duplicate_and_empty_entity_ids() {
        let mut world = World::default();
        world.spawn(entity("player", &[])).unwrap();

        assert_eq!(
            world.spawn(entity("player", &[])),
            Err(WorldError::DuplicateEntityId("player".into()))
        );
        assert_eq!(world.spawn(entity("", &[])), Err(WorldError::EmptyEntityId));
    }

    #[test]
    fn queries_only_live_entities_and_rejects_orphan_components() {
        let mut world = World::default();
        world
            .spawn(entity("player", &["transform", "camera"]))
            .unwrap();
        world.spawn(entity("prop", &["transform"])).unwrap();
        let required = vec!["transform".to_owned(), "camera".to_owned()];

        let matches = world
            .entities_with_components(&required)
            .map(|entity| entity.uid.as_str())
            .collect::<Vec<_>>();
        assert_eq!(matches, vec!["player"]);
        assert_eq!(
            world.add_component("missing", "transform", ComponentData::new()),
            Err(WorldError::EntityNotFound("missing".into()))
        );
    }

    #[test]
    fn preserves_zones_and_rejects_duplicates() {
        let zone = WorldZone {
            id: "spawn".into(),
            label: "Spawn".into(),
            x: 0.0,
            y: 0.0,
            width: 10.0,
            height: 10.0,
            metadata: serde_json::Map::new(),
        };
        let mut world = World::default();
        world.add_zone(zone.clone()).unwrap();

        assert_eq!(
            world.add_zone(zone),
            Err(WorldError::DuplicateZoneId("spawn".into()))
        );
        assert_eq!(world.zones().count(), 1);
    }
}
