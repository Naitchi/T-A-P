use super::super::struct_world_data::WorldData;
use crate::game::struct_world_config::NpcStats;
use crate::game::trait_view::View;
use crate::protocol::struct_commands::Command;
use crate::utils::utiles_assets::fill_walls;
use shared::entity_state::EntityState;
use shared::protocol::Room;
use shared::protocol::{CommandValue, ProtocolError, ServerEvent};
use std::collections::HashMap;

impl WorldData {
    pub fn cmd_look(
        &mut self,
        command: &mut Command,
    ) -> Result<(CommandValue, Option<Vec<ServerEvent>>), ProtocolError> {
        if command.parameters.len() != 0 {
            return Err(ProtocolError::InvalidArguments);
        }
        if command.username == "" {
            return Err(ProtocolError::internal("Error username unknown.\n"));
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
                .ok_or(ProtocolError::internal("Room not found"))?;

            // let location = self.world_config.world.locations.get(&room_name).ok_or("Location not found")?;
            // let location = self
            //     .world_config
            //     .world
            //     .locations
            //     .values()
            //     .find(|location| location.name == room_name)
            //     .clone()
            //     .unwrap();
            let location = self
            .location_state
            .get(&id_room)
            .ok_or(ProtocolError::internal("Error location not found"))?;

            // let lst_players = self
            //     .players_state
            //     .iter()
            //     .filter(|(_, player)| player.get_location() == room_name)
            //     .map(|(name, _)| name.clone())
            //     .collect();
            let mut lst_npcs: Vec<EntityState> = Vec::new();
            for npc_id in location.npcs_id.clone() {
                // let npc: String = spawn_config.npc_type.clone();
                // for _ in 0..spawn_config.count {
                //     lst_npcs.push(spawn_config.npc_type.clone());
                let npc_entity = self.pnj_state.get(&npc_id)
                .ok_or(ProtocolError::internal("Error npc not found"))?;
                let npc_state = npc_entity.get_state();
                lst_npcs.push(npc_state);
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
            let mut items_view = Vec::new();
            for i in location.items.clone() {
                let item =
                    self.items.get(&i).ok_or(ProtocolError::internal(
                        &format!("Err item not found by key {}\n", i),
                    ))?;
                items_view.push(item.get_view());
            }
            let walls = fill_walls(&location.seed);
            let mut players_coord: Vec<(String, (f32, f32))> = Vec::new();
            let players_name = self.get_room_players(&room_name);
            for name in players_name {
                let entity_player = self.get_entity(&name)?;
                players_coord.push((name.clone(), entity_player.get_coord()));
            }
            let players_fight = self.get_players_fight(&room_name)?;
            let room = Room {
                id: id_room,
                name: room_name,
                description: location.description.clone(),
                exits,
                players_coord: players_coord,
                items: items_view,
                npcs: lst_npcs,
                walls: walls,
                players_in_fight: players_fight
            };
            return Ok((CommandValue::LookValue(room), None));
        }
        else {
            return Err(ProtocolError::internal("Error location not found"));
        }
    }
}
