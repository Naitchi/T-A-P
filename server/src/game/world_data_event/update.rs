use crate::game::{struct_world_data::WorldData, trait_view::View};
use crate::utils::utiles_assets::fill_walls;
use shared::entity_state::EntityState;
use shared::protocol::{
    PlayerRespawn, ProtocolError, Room, ServerEvent, UpdateInventory,
};
use std::collections::HashMap;

impl WorldData {
    pub fn update_fight(
        &self,
        fight_id: &str,
    ) -> Result<ServerEvent, ProtocolError> {
        let fight_private =
            self.fights_state
                .get(fight_id)
                .ok_or(ProtocolError::internal(
                    format!("Err fight unknown fight_id = {}\n", fight_id)
                        .as_ref(),
                ))?;
        let fight = self.get_info_for_client(fight_private);
        let event = ServerEvent::UpdateFight(fight);
        Ok(event)
    }

    pub fn update_room(
        &self,
        room_id: &str,
    ) -> Result<ServerEvent, ProtocolError> {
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
                .get(&i)
                .ok_or(ProtocolError::internal(&format!(
                    "Error item not found by key {}",
                    i.clone()
                )))?
                .id
                .clone();
            let item =
                self.items.get(&item_id).ok_or(ProtocolError::internal(
                    &format!("Err item not found by id {}", item_id),
                ))?;
            items_view.push(item.get_view());
        }
        let mut players_coord: Vec<(String, (f32, f32))> = Vec::new();
        for name in lst_player {
            let entity_player = self.get_entity(&name)?;
            let coord = entity_player.get_coord();
            players_coord.push((name.clone(), coord));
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

        let walls = fill_walls(&location.seed);
        let players_in_fight = self.get_players_fight(&room_name)?;
        let npc_descriptions = self.npc_descriptions(&pnj_states);
        let room = Room {
            id: room_id.to_string(),
            name: room_name,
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

    pub fn npc_descriptions(
        &self,
        npcs: &[EntityState],
    ) -> HashMap<String, String> {
        npcs.iter()
            .filter_map(|state| {
                let entity = self.get_entity(&state.id).ok()?;
                let definition =
                    self.world_config.npcs.get(&entity.get_npc_type())?;
                Some((state.id.clone(), definition.description.clone()))
            })
            .collect()
    }

    pub fn update_inventory(
        &self,
        player_name: &str,
    ) -> Result<ServerEvent, ProtocolError> {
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

    pub fn room_update_of(&self, room_name: &str) -> Option<ServerEvent> {
        if let Some(room_id) = self.map_location_name_id.get(room_name) {
            if let Ok(event) = self.update_room(&room_id) {
                return Some(event);
            }
        }
        None
    }

    pub fn respawn_player(
        &mut self,
        name: &str,
    ) -> Result<Vec<ServerEvent>, ProtocolError> {
        let mut events = Vec::new();
        let spawn_name = self
            .world_config
            .world
            .locations
            .get("start")
            .ok_or(ProtocolError::internal("Err no start location"))?
            .name
            .clone();
        self.respawn_dead_npcs("start");
        let player = self.get_entity_mut(name)?;
        let old_room_id = player.get_location_id();
        player.respawn(&spawn_name, "start")?;
        let hp = *player.get_hp()?;
        events.push(ServerEvent::Respawn(PlayerRespawn {
            player_name: name.to_string(),
            room: spawn_name,
            hp,
        }));
        if old_room_id != "start" {
            if let Ok(event) = self.update_room(&old_room_id) {
                events.push(event);
            }
        }
        if let Ok(event) = self.update_room("start") {
            events.push(event);
        }
        Ok(events)
    }

    pub fn respawn_dead_npcs(&mut self, room_id: &str) {
        let Some(location) = self.location_state.get(room_id) else {
            return;
        };
        let room_name = location.name.clone();
        if !self.get_room_players(&room_name).is_empty() {
            return;
        }
        let Some(location) = self.location_state.get_mut(room_id) else {
            return;
        };
        let dead_npcs_id = location.dead_npcs_id.clone();
        location.dead_npcs_id.clear();
        for npc_id in dead_npcs_id {
            if let Some(npc) = self.pnj_state.get_mut(&npc_id) {
                npc.restore_hp();
                npc.set_location(&room_name, room_id);
                location.npcs_id.push(npc_id);
            }
        }
    }
}
