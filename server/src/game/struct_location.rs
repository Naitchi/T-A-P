use crate::game::{struct_world_config::LocationConfig, struct_world_data::WorldData};
use serde::Deserialize;
use shared::{protocol::ProtocolError, tiles_enum::Tile};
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
    pub dead_npcs_id: Vec<Uuid>,
    pub players_name: Vec<String>,
    pub map: Vec<Vec<Vec<Tile>>>,
}

#[derive(Debug, Deserialize, Clone)]
pub struct Spawn {
    pub npc_type: String,
    pub count: usize,
}

impl Location {
    pub fn new(
        lc: &LocationConfig,
        items_id: Vec<Uuid>,
        npcs_id: Vec<Uuid>,
        exits: HashMap<String, Uuid>,
        map: Vec<Vec<Vec<Tile>>>,
    ) -> Location {
        Location {
            id: lc.id.clone(),
            name: lc.name.clone(),
            description: lc.description.clone(),
            exits: exits,
            seed: lc.seed.clone(),
            items: items_id.clone(),
            npcs_id: npcs_id,
            dead_npcs_id: Vec::new(),
            players_name: Vec::new(),
            map: map,
        }
    }

    pub fn get_players_in(&self) -> Vec<String> {
        self.players_name.clone()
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
