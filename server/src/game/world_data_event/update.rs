use crate::game::{struct_world_data::WorldData, trait_view::View};
use crate::game::struct_location::Location;
use shared::entity_state::EntityState;
use shared::protocol::{ProtocolError, Room, ServerEvent, UpdateInventory};
use uuid::Uuid;
use std::collections::HashMap;
use crate::utils::utiles_assets::fill_walls;


impl WorldData {
    pub fn update_fight(&self, fight_id: &Uuid) -> Result<ServerEvent, ProtocolError> {
        let fight_private = self.fights_state
        .get(fight_id)
        .ok_or(ProtocolError::internal(format!("Err fight unknown fight_id = {}\n", fight_id).as_ref()))?;
        let fight = self.get_info_for_client(fight_private)?;
        let event = ServerEvent::UpdateFight(fight);
        Ok(event)
    }

    pub fn update_room(&self, room_id: &Uuid) -> Result<ServerEvent, ProtocolError> {
        let location: &Location = self.get_location(room_id)?;
        let lst_player = self.get_players_in(room_id);
        let mut items_view = Vec::new();
        for i in location.items.clone() {
            let item = self
                .items_state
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
        let npcs_id = location.npcs_id.clone(); 
        let mut pnj_states: Vec<EntityState> = Vec::new();
        for id in npcs_id {
            let state = self.get_entity_state(String::from(id.clone()).as_str())?;
            pnj_states.push(state);
        }

        let walls = fill_walls(&location.seed);
        let players_in_fight = self.get_players_fight(room_id)?;
        let npc_descriptions = self.npc_descriptions(&pnj_states);
        let room = Room {
            id: room_id.clone(),
            name: location.name.clone(),
            description: location.description.clone(),
            exits: location.exits.clone(),
            players_coord,
            items: items_view,
            npcs: pnj_states,
            walls,
            players_in_fight,
            npc_descriptions,
        };
        let event = ServerEvent::UpdateRoom(room);
        Ok(event)
    }

    pub fn update_inventory(&self, player_name: &str) -> Result<ServerEvent, ProtocolError> {
        let entity_player = self
            .players_state
            .get(player_name)
            .ok_or(ProtocolError::internal("Err player unknown.\n"))?;
        // let inventory_view = entity_player.get_inventory().get_view();
        let inventory_view = self.get_inventory_view(entity_player.get_inventory())?;
        let update_inv = UpdateInventory {
            player_name: entity_player.get_name(),
            inventory_view,
        };
        let event = ServerEvent::UpdateInventory(update_inv);
        Ok(event)
    }

    pub fn npc_descriptions(&self, npcs: &[EntityState]) -> HashMap<String, String> {
        npcs.iter()
            .filter_map(|state| {
                let entity = self.get_entity(String::from(state.id).as_str()).ok()?;
                let definition =
                    self.world_config.npcs.get(&entity.get_npc_type())?;
                Some((String::from(state.id.clone()), definition.description.clone()))
            })
            .collect()
    }
}
