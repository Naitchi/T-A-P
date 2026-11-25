use super::super::struct_world_data::WorldData;
use crate::game::trait_view::View;
use crate::protocol::struct_commands::Command;
use crate::utils::utiles_assets::fill_walls;
use shared::entity_state::EntityState;
use shared::protocol::Room;
use shared::protocol::{CommandValue, ProtocolError, ServerEvent};
use uuid::Uuid;
use std::collections::HashMap;

impl WorldData {
    // TODO fix cmd look with playerstate, items_state, locations_state
    // DO NOT USE world_config
    pub fn cmd_look(
        &mut self,
        command: &mut Command,
    ) -> Result<(CommandValue, Option<Vec<ServerEvent>>), ProtocolError> {
        if !command.parameters.is_empty() {
            return Err(ProtocolError::InvalidArguments);
        }
        if command.username.is_empty() {
            return Err(ProtocolError::internal("Error username unknown.\n"));
        }
        let player = self.get_entity(&command.username)?;
        let player_loc_id = player.get_location_id();
        let loc = self.get_room(&player_loc_id)?;
        let mut players_coord: Vec<(String, (f32, f32))> = Vec::new();
        let players_name = self.get_players_in(&player_loc_id);
        for name in players_name {
            let entity_player = self.get_entity(&name)?;
            players_coord.push((name.clone(), entity_player.get_coord()));
        }
        let mut items_view = Vec::new();
        for item_id in loc.items {
            let item = self.get_item(&item_id)?;
            let item_view = item.get_view();
            items_view.push(item_view);
        }
        let mut npcs_view = Vec::new();
        for npc_id in loc.npcs_id {
            let npc_id_str = String::from(&npc_id);
            let npc = self.get_entity(&npc_id_str)?;
            let npc_view = npc.get_state();
            npcs_view.push(npc_view);
        }
        let walls = fill_walls(&loc.seed);
        let players_fight = self.get_players_fight(&room_name)?;
        let npc_descriptions = self.npc_descriptions(&lst_npcs);
        let room = Room {
            id: loc.id.copy(),
            name: loc.name.clone(),
            description: loc.description.clone(),
            exits: loc.exits.clone(),
            players_coord:players_coord,
            items: items_view,
            npcs: npcs_view,
            walls: walls,
            players_in_fight: players_fight,
            npc_descriptions:npc_descriptions,
        };
        // let entity_player = self.players_state.get(&command.username).unwrap();
        // if self
        //     .world_config
        //     .world
        //     .locations
        //     .values()
        //     .any(|location| location.name == entity_player.get_location())
        // {
        //     let room_name = self
        //         .players_state
        //         .get(&command.username)
        //         .unwrap()
        //         .get_location();
        //     let id_room = self
        //         .world_config
        //         .world
        //         .locations
        //         .iter()
        //         .find(|(_, loc)| loc.name == room_name)
        //         .map(|(key, _)| key.clone())
        //         .ok_or(ProtocolError::internal("Room not found"))?;

        //     let location = self
        //         .world_config
        //         .world
        //         .locations
        //         .values()
        //         .find(|location| location.name == room_name)
        //         .unwrap();

        //     let npcs_id = self
        //         .location_state
        //         .get(&id_room)
        //         .ok_or(ProtocolError::internal("Error location not found"))?
        //         .npcs_id
        //         .clone();
        //     let mut lst_npcs: Vec<EntityState> = Vec::new();
        //     for npc_id in npcs_id {
        //         let npc_entity = self.pnj_state.get(&npc_id)
        //         .ok_or(ProtocolError::internal("Error npc not found"))?;
        //         lst_npcs.push(npc_entity.get_state());
        //     }
        //     let exits: HashMap<String, String> = location
        //         .exits
        //         .iter()
        //         .map(|(direction, location_id)| {
        //             let location_name = self
        //                 .world_config
        //                 .world
        //                 .locations
        //                 .get(location_id)
        //                 .map(|loc| loc.name.clone())
        //                 .unwrap();

        //             (direction.clone(), location_name)
        //         })
        //         .collect();
        //     let mut items_view = Vec::new();
        //     for i in location.items.clone() {
        //         let item_id = self
        //         .world_config
        //         .items.get(&i)
        //         .ok_or(ProtocolError::internal(
        //             &format!("Error item not found by key {}\n", i),
        //         ))?
        //         .id.clone();
        //         let item =
        //             self.items.get(&item_id).ok_or(ProtocolError::internal(
        //                 &format!("Err item not found by id {}\n", item_id),
        //             ))?;
        //         items_view.push(item.get_view());
        //     }
        //     let walls = fill_walls(&location.seed);
        //     let mut players_coord: Vec<(String, (f32, f32))> = Vec::new();
        //     let players_name = self.get_room_players(&room_name);
        //     for name in players_name {
        //         let entity_player = self.get_entity(&name)?;
        //         players_coord.push((name.clone(), entity_player.get_coord()));
        //     }
        //     let players_fight = self.get_players_fight(&room_name)?;
        //     let npc_descriptions = self.npc_descriptions(&lst_npcs);
    //         let room = Room {
    //             id: id_room,
    //             name: room_name,
    //             description: location.description.clone(),
    //             exits,
    //             players_coord,
    //             items: items_view,
    //             npcs: lst_npcs,
    //             walls,
    //             players_in_fight: players_fight,
    //             npc_descriptions,
    //         };
    //         Ok((CommandValue::LookValue(room), None))
    //     } else {
    //         Err(ProtocolError::internal("Error location not found"))
    //     }
    }
}
