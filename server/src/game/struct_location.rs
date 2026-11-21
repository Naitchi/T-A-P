use serde::{Deserialize};
use shared::protocol::ProtocolError;
use std::collections::HashMap;
use crate::game::{struct_world_config::{LocationConfig, SpawnConfig}, struct_world_data::WorldData};

use super::struct_world_config::generate_uuid;

#[derive(Debug, Deserialize)]
pub struct Location {
    pub id: String,
    pub name: String,
    pub description: String,
    pub exits: HashMap<String, String>,
    pub seed: Vec<String>,
    pub items: Vec<String>, // item_id
    pub spawns: Vec<Spawn>,
}

#[derive(Debug, Deserialize, Clone)]
pub struct Spawn{
    pub npc_type: String,
    pub count: usize,
}

impl Spawn {
    fn new(spawn_conf: SpawnConfig) -> Spawn {
        Spawn {
            npc_type: spawn_conf.npc_type.clone(),
            count: spawn_conf.count.clone()
        }
    }
}

impl Location {
    pub fn new(lc: &LocationConfig, items_id: Vec<String>) -> Location {
        let mut spawns: Vec<Spawn> = Vec::new();
        for s in lc.spawns.clone() {
            spawns.push(Spawn::new(s));
        }
        let id = generate_uuid().to_string();
        Location {
            id:id,
            name:lc.name.clone(),
            description:lc.description.clone(),
            exits:lc.exits.clone(),
            seed:lc.seed.clone(),
            items:items_id.clone(),
            spawns:spawns
        }
    }

}

impl WorldData {
    pub fn get_location(&self, location_id: &str) -> Result<&Location, ProtocolError> {
        self.locations_state.get(location_id).ok_or(ProtocolError::LocationNotFound)
    }

    pub fn get_mut_location(&mut self, location_id: &str) -> Result<&mut Location, ProtocolError> {
        self.locations_state.get_mut(location_id).ok_or(ProtocolError::LocationNotFound)
    }
}