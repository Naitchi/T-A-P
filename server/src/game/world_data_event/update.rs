use crate::game::{struct_world_data::WorldData, trait_view::View};
use crate::utils::utiles_assets::fill_walls;
use shared::protocol::{ProtocolError, Room, ServerEvent, UpdateInventory};
use shared::struct_fight::Fight;
use crate::game::struct_location::Location;

impl WorldData {
    pub fn update_fight(&self, fight_id: &str) -> Result<ServerEvent, ProtocolError> {
        println!("test print fightstates = {:#?}", self.fights_state);
        let fight_private = self
            .fights_state
            .get(fight_id)
            .ok_or(ProtocolError::internal(
                format!("Err fight unknown fight_id = {}\n", fight_id).as_ref(),
            ))?;
        let states_of = |team: &Vec<String>| {
            team.iter()
                .filter_map(|name| self.get_entity(name).ok())
                .map(|entity| entity.get_state())
                .collect()
        };
        let fight = Fight {
            id: fight_private.id(),
            status: fight_private.status().clone(),
            turn_nb: *fight_private.turn_nb(),
            player_turn: fight_private.current_player().cloned(),
            red: states_of(&fight_private.red()),
            blue: states_of(&fight_private.blue()),
        };
        let event = ServerEvent::UpdateFight(fight);
        Ok(event)
    }

    pub fn update_room(&self, room_id: &str) -> Result<ServerEvent, ProtocolError> {
        // let location = self
        // .world_config
        // .world
        // .locations
        // .get(room_id)
        // .ok_or(ProtocolError::internal("Err location unknown\n"))?;
        let location: &Location = self.get_location(room_id)?;
        // let room_name = location.name.clone();
        let lst_player = self.get_room_players(room_id);
        let lst_npcs = self.get_room_npcs(room_id);
        // let mut lst_npcs: Vec<String> = Vec::new();
        // for spawn_config in location.spawns.iter() {
        //     for _ in 0..spawn_config.count {
        //         lst_npcs.push(spawn_config.npc_type.clone());
        //     }
        // }
        let mut items_view = Vec::new();
        for i in location.items.clone() {
            // let item_id = self
            //     .world_config
            //     .items
            //     .get(&i)
            //     .ok_or(ProtocolError::internal(&format!(
            //         "Error item not found by key {}",
            //         i.clone()
            //     )))?
            //     .id
            //     .clone();
            println!("{i}");
            let item = self
                .items
                .get(&i)
                .ok_or(ProtocolError::internal(&format!(
                    "Err item not found by id {}",
                   i 
                )))?;
            items_view.push(item.get_view());
        }
        let mut players_coord: Vec<(String, (f32, f32))> = Vec::new();
        for name in lst_player {
            let entity_player = self.get_entity(&name)?;
            let coord = entity_player.get_coord();
            players_coord.push((name.clone(), coord));
        }
        let mut pnj_coord: Vec<(String, (f32, f32))> = Vec::new();
        for name in lst_npcs.clone() {
            let entity_pnj = self.get_entity(&name)?;
            let coord = entity_pnj.get_coord();
            pnj_coord.push((name.clone(), coord));
        }
        let walls = fill_walls(&location.seed);
        let players_in_fight = self.get_players_fight(room_id)?;
        let room = Room {
            id: room_id.to_string(),
            name: location.name.clone(),
            description: location.description.clone(),
            exits: location.exits.clone(),
            players_coord,
            pnj_coord,
            items: items_view,
            npcs: lst_npcs,
            walls,
            players_in_fight,
        };
        let event = ServerEvent::UpdateRoom(room);
        Ok(event)
    }

    pub fn update_inventory(&self, player_name: &str) -> Result<ServerEvent, ProtocolError> {
        let entity_player = self
            .players_state
            .get(player_name)
            .ok_or(ProtocolError::internal("Err player unknown.\n"))?;
        let inventory_view = entity_player.get_inventory().get_view();
        let update_inv = UpdateInventory {
            player_name: entity_player.get_name(),
            inventory_view,
        };
        let event = ServerEvent::UpdateInventory(update_inv);
        Ok(event)
    }
}
