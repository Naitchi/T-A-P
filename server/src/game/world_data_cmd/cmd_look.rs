use super::super::struct_world_data::WorldData;
use crate::protocol::struct_commands::Command;
use shared::protocol::CommandValue;
use shared::protocol::Room;
use std::collections::HashMap;

impl WorldData {
    pub fn cmd_look(&mut self, command: &Command) -> Result<CommandValue, String> {
        if command.parameters.len() != 0 {
            return Err("Error parameter for cmd LOOK: expected 0 argument\n".to_string());
        }
        if command.username == "" {
            return Err("Error username unknown.\n".to_string());
        }
        let entity_player = self.players_state.get(&command.username).unwrap();
        if self
            .world_config
            .world
            .locations
            .values()
            .any(|location| location.name == entity_player.get_location())
        {
            let room_name = self
                .players_state
                .get(&command.username)
                .unwrap()
                .get_location();
            let id_room = self
                .world_config
                .world
                .locations
                .iter()
                .find(|(_, loc)| loc.name == room_name)
                .map(|(key, _)| key.clone())
                .ok_or("Room not found")?;

            // let location = self.world_config.world.locations.get(&room_name).ok_or("Location not found")?;
            let location = self
                .world_config
                .world
                .locations
                .values()
                .find(|location| location.name == room_name)
                .clone()
                .unwrap();

            let lst_players = self
                .players_state
                .iter()
                .filter(|(_, player)| player.get_location() == room_name)
                .map(|(name, _)| name.clone())
                .collect();
            let mut lst_npcs: Vec<String> = Vec::new();
            for spawn_config in location.spawns.iter() {
<<<<<<< HEAD
                // let npc: String = self
                //     .world_config
                //     .npcs
                //     .get(&spawn_config.npc_type)
                //     .unwrap()
                //     .name
                //     .clone();
                let npc: String = spawn_config.npc_type.clone();
=======
                let npc: String = self
                    .world_config
                    .npcs
                    .get(&spawn_config.npc_type)
                    .unwrap()
                    .name
                    .clone();
>>>>>>> origin
                for _ in 0..spawn_config.count {
                    lst_npcs.push(npc.clone());
                }
            }
            let exits: HashMap<String, String> = location
                .exits
                .iter()
                .map(|(direction, location_id)| {
                    let location_name = self
                        .world_config
                        .world
                        .locations
                        .get(location_id)
                        .map(|loc| loc.name.clone())
                        .unwrap();

                    (direction.clone(), location_name)
                })
                .collect();
            let room = Room {
                id: id_room,
                name: room_name,
                description: location.description.clone(),
                exits,
                players: lst_players,
                items: location.items.clone(),
                npcs: lst_npcs,
            };
            return Ok(CommandValue::LookValue(room));
        } else {
            return Err("Error location not found".to_string());
        }
    }
}
