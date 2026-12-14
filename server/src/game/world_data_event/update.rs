use crate::game::struct_location::Location;
use crate::game::{struct_world_data::WorldData, trait_view::View};
use crate::utils::logger::{log, Level};
use serde_json::json;
use shared::entity_state::EntityState;
use shared::protocol::{PlayerRespawn, ProtocolError, Room, ServerEvent, UpdateInventory};
use std::collections::HashMap;
use uuid::Uuid;

impl WorldData {
    pub fn update_fight(&self, fight_id: &Uuid) -> Result<ServerEvent, ProtocolError> {
        let fight_private = self
            .fights_state
            .get(fight_id)
            .ok_or(ProtocolError::internal(
                format!("Err fight unknown fight_id = {}\n", fight_id).as_ref(),
            ))?;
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
        let mut players_names: Vec<String> = Vec::new();
        for name in lst_player {
            players_names.push(name.clone());
        }
        let mut players_states: Vec<EntityState> = Vec::new();
        for id in players_names {
            let state = self.get_entity_state(&id)?;
            players_states.push(state);
        }
        let npcs_id = location.npcs_id.clone();
        let mut pnj_states: Vec<EntityState> = Vec::new();
        for id in npcs_id {
            let id_str = String::from(id);
            let state = self.get_entity_state(&id_str)?;
            pnj_states.push(state);
        }

        let players_in_fight = self.get_players_fight(room_id)?;
        let npc_descriptions = self.npc_descriptions(&pnj_states);
        let room = Room {
            id: *room_id,
            name: location.name.clone(),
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

    pub fn update_inventory(&self, player_name: &str) -> Result<ServerEvent, ProtocolError> {
        let entity_player = self
            .players_state
            .get(player_name)
            .ok_or(ProtocolError::internal("Err player unknown.\n"))?;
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
                let definition = self.world_config.npcs.get(&entity.get_npc_type())?;
                Some((
                    String::from(state.id),
                    definition.description.clone(),
                ))
            })
            .collect()
    }

    pub fn room_update_of(&self, room_id: &Uuid) -> Option<ServerEvent> {
        self.update_room(room_id).ok()
    }

    pub fn respawn_player(&mut self, name: &str) -> Result<Vec<ServerEvent>, ProtocolError> {
        let mut events = Vec::new();
        let spawn = self
            .world_config
            .world
            .locations
            .get("start")
            .ok_or(ProtocolError::internal("Err no start location"))?;
        let spawn_id = spawn.id;
        let spawn_name = spawn.name.clone();
        self.respawn_dead_npcs(&spawn_id)?;
        let player = self.get_entity_mut(name)?;
        let old_room_id = player.get_location_id();
        player.respawn(&spawn_name, &spawn_id)?;
        let player_name = player.get_name();
        let hp = *player.get_hp()?;
        log(
            Level::Info,
            "player_respawned",
            json!({ "player": name, "from": old_room_id, "room": spawn_id, "room_name": spawn_name, "hp": hp }),
        );
        events.push(ServerEvent::Respawn(PlayerRespawn {
            player_name: name.to_string(),
            room: spawn_name,
            hp,
        }));
        if old_room_id != spawn_id {
            if let Ok(event) = self.update_room(&old_room_id) {
                events.push(event);
            }
        }
        if let Ok(event) = self.update_room(&spawn_id) {
            events.push(event);
        }
        let p_state = self.get_entity_state(&player_name)?;
        events.push(ServerEvent::UpdatePlayerState(p_state));
        Ok(events)
    }

    pub fn respawn_dead_npcs(&mut self, room_id: &Uuid) -> Result<(), ProtocolError> {
        let players_in = self.get_players_in(room_id);
        if !players_in.is_empty() {
            return Ok(());
        }
        let Some(location) = self.locations_state.get_mut(room_id) else {
            return Ok(());
        };
        let room_name = location.name.clone();
        let dead_npcs_id = location.dead_npcs_id.clone();
        location.dead_npcs_id.clear();
        for npc_id in dead_npcs_id {
            if let Some(npc) = self.pnj_state.get_mut(&npc_id) {
                npc.restore_hp();
                npc.set_location(&room_name, room_id);
                location.npcs_id.push(npc_id);
                log(
                    Level::Info,
                    "npc_respawned",
                    json!({ "npc": npc_id, "npc_name": npc.get_name(), "room": room_id }),
                );
            }
        }
        Ok(())
    }
}
