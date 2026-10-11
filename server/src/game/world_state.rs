use std::collections::HashMap;
use shared::protocol::{Room};
use crate::game::{player::Entity, world_config::WorldConfig};
use uuid::Uuid;

pub struct WorldState {
    pub players: HashMap<String, Entity>,
    pub locations: HashMap<String, Room>,
}

impl  WorldState {
    pub fn new(world_config: &WorldConfig) -> WorldState{
        let mut locations: HashMap<String, Room> = HashMap::new();
        for (room_name, loc_config) in world_config.world.locations.iter() {
            let loc_state = Room {
                id : Uuid::new_v4().to_string(),
                name : room_name.clone(),
                description : loc_config.description.clone(),
                exits : loc_config.exits.clone(),
                players : Vec::new(),
                items: loc_config.items.clone(),
                npcs: world_config.npcs.keys().cloned().collect(),
            };
            locations.insert(room_name.clone(), loc_state);
        }

        WorldState {
            players: HashMap::new(),
            locations: locations
        }
    }
}