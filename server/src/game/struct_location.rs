use crate::game::{struct_world_config::LocationConfig, struct_world_data::WorldData};
use serde::Deserialize;
use shared::protocol::ProtocolError;
use std::collections::HashMap;
use uuid::Uuid;

#[derive(Debug, Deserialize)]
pub struct Location {
    pub id: Uuid,
    pub name: String,
    pub description: String,
    pub exits: HashMap<String, Uuid>,
    pub seed: Vec<String>,
    pub items: Vec<Uuid>, // item_id
    pub npcs_id: Vec<Uuid>,
    pub players_name: Vec<String>,
}

#[derive(Debug, Deserialize, Clone)]
pub struct Spawn {
    pub npc_type: String,
    pub count: usize,
}

// impl Spawn {
//     fn new(spawn_conf: SpawnConfig) -> Spawn {
//         Spawn {
//             npc_type: spawn_conf.npc_type.clone(),
//             count: spawn_conf.count.clone()
//         }
//     }
// }

impl Location {
    pub fn new(
        lc: &LocationConfig,
        items_id: Vec<Uuid>,
        npcs_id: Vec<Uuid>,
        exits: HashMap<String, Uuid>,
    ) -> Location {
        Location {
            id: lc.id.clone(),
            name: lc.name.clone(),
            description: lc.description.clone(),
            exits: exits,
            seed: lc.seed.clone(),
            items: items_id.clone(),
            npcs_id: npcs_id,
            players_name: Vec::new(),
        }
    }
}

impl WorldData {
    pub fn get_location(&self, location_id: &Uuid) -> Result<&Location, ProtocolError> {
        self.locations_state
            .get(location_id)
            .ok_or(ProtocolError::LocationNotFound)
    }

    pub fn get_mut_location(&mut self, location_id: &Uuid) -> Result<&mut Location, ProtocolError> {
        self.locations_state
            .get_mut(location_id)
            .ok_or(ProtocolError::LocationNotFound)
    }
}
