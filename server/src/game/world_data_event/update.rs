use crate::game::struct_player::Entity;
use crate::game::{struct_world_data::WorldData, trait_view::View};
use crate::utils::utiles_assets::fill_walls;
use shared::entity_state::EntityState;
use shared::protocol::{ProtocolError, Room, ServerEvent, UpdateInventory};
use std::collections::HashMap;

impl WorldData {
    pub fn update_fight(&self, fight_id: &str) -> Result<ServerEvent, ProtocolError> {
        let fight_private = self
            .fights_state
            .get(fight_id)
            .ok_or(ProtocolError::internal(
                format!("Err fight unknown fight_id = {}\n", fight_id).as_ref(),
            ))?;
        let fight = self.get_info_for_client(fight_private);
        let event = ServerEvent::UpdateFight(fight);
        Ok(event)
    }

    pub fn update_room(&self, room_id: &str) -> Result<ServerEvent, ProtocolError> {
        let location = self
            .world_config
            .world
            .locations
            .get(room_id)
            .ok_or(ProtocolError::internal("Error location not found"))?;
        let room_name = location.name.clone();
        let lst_player = self.get_room_players(&room_name);
        let npcs_id = self
            .location_state
            .get(room_id)
            .ok_or(ProtocolError::internal("Error location not found"))?
            .npcs_id
            .clone();
        let mut items_view = Vec::new();
        for i in location.items.clone() {
            let item_id = self
                .world_config
                .items
                .get(&i.id)
                .ok_or(ProtocolError::internal(&format!(
                    "Error item not found by key {}",
                    i.id.clone()
                )))?
                .id
                .clone();
            let item = self
                .items
                .get(&item_id)
                .ok_or(ProtocolError::internal(&format!(
                    "Err item not found by id {}",
                    item_id
                )))?;
            let mut view = item.get_view();
            view.pos = (i.x, i.y);
            items_view.push(view);
        }
        let mut players_names: Vec<String> = Vec::new();
        for name in lst_player {
            let entity_player = self.get_entity(&name)?;
            players_names.push(name.clone());
        }
        let mut players_states: Vec<EntityState> = Vec::new();
        for id in players_names {
            let npc_entity = self
                .players_state
                .get(&id)
                .ok_or(ProtocolError::internal("Error npc not found"))?;
            let state = npc_entity.get_state();
            players_states.push(state);
        }
        let mut pnj_states: Vec<EntityState> = Vec::new();
        for id in npcs_id {
            let npc_entity = self
                .pnj_state
                .get(&id)
                .ok_or(ProtocolError::internal("Error npc not found"))?;
            let state = npc_entity.get_state();
            pnj_states.push(state);
        }

        let players_in_fight = self.get_players_fight(&room_name)?;
        let npc_descriptions = self.npc_descriptions(&pnj_states);
        let room = Room {
            id: room_id.to_string(),
            name: room_name,
            description: location.description.clone(),
            exits: location.exits.clone(),
            players: players_states,
            items: items_view,
            npcs: pnj_states,
            walls: location.map.clone(),
            players_in_fight,
            npc_descriptions,
        };
        let event = ServerEvent::UpdateRoom(room);
        Ok(event)
    }

    pub fn npc_descriptions(&self, npcs: &[EntityState]) -> HashMap<String, String> {
        npcs.iter()
            .filter_map(|state| {
                let entity = self.get_entity(&state.id).ok()?;
                let definition = self.world_config.npcs.get(&entity.get_npc_type())?;
                Some((state.id.clone(), definition.description.clone()))
            })
            .collect()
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
