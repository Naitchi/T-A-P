use crate::game::struct_world_data::WorldData;
use shared::protocol::{
    GroupJoin, GroupLeave, GroupUpdateLeader, PlayerMoveRoom, ProtocolError, ServerEvent,
};

impl WorldData {
    pub fn encode_event(&self, event: ServerEvent) -> Result<(String, Vec<String>), ProtocolError> {
        let message = event
            .to_response()
            .map_err(|e| ProtocolError::internal(&e.to_string()))?;
        let recipients = match event {
            ServerEvent::UpdatePlayerEquipement(event) => Ok(event.players_in_room),
            ServerEvent::GroupInvite(event) => Ok(vec![event.to_name]),
            ServerEvent::GroupInvited(event) => {
                let group = self
                    .groups_state
                    .get(&event.group_name)
                    .ok_or(ProtocolError::GroupNotFound)?;
                let members = group.members.clone();
                Ok(members)
            }
            ServerEvent::ServerQuit | ServerEvent::ServerConnect => {
                let players = self.players_state.keys().cloned().collect();
                Ok(players)
            }
            ServerEvent::GroupJoin(event) => self.evt_group_join(event),
            ServerEvent::GroupLeave(event) => self.evt_group_leave(event),
            ServerEvent::GroupNewLeader(event) => self.evt_group_update_leader(event),
            ServerEvent::RoomEnter(event) => self.evt_move_to_room(event),
            ServerEvent::RoomLeave(event) => {
                let room = self.get_location(&event.from_room)?;
                let p_in_room = self.get_players_in(&room.id);
                Ok(p_in_room)
            }
            ServerEvent::UpdateRoom(event) => {
                let lst_player = event
                    .players
                    .iter()
                    .map(|entity| entity.name.clone())
                    .collect();
                Ok(lst_player)
            }
            ServerEvent::UpdateInventory(event) => Ok(vec![event.player_name]),
            ServerEvent::Chat(event) => Ok(vec![event.to]),
            ServerEvent::InitFight(event) => Ok(event.players_in_room),
            ServerEvent::JoinFight(event) => Ok(event.players),
            ServerEvent::UpdateQuests(event) => Ok(vec![event.player_name]),
            ServerEvent::UpdateFight(event) => {
                let players = event
                    .red
                    .iter()
                    .chain(event.blue.iter())
                    .map(|entity| entity.name.clone())
                    .filter(|name| self.players_state.contains_key(name))
                    .collect();
                Ok(players)
            }
            ServerEvent::PlayerReward(event) => Ok(vec![event.player_name]),
            ServerEvent::FightLog(event) | ServerEvent::ItemUsed(event) => Ok(event.players),
            ServerEvent::Respawn(event) => Ok(vec![event.player_name]),
            ServerEvent::UpdatePlayerState(event) => Ok(vec![event.name.clone()]),
            ServerEvent::UpdatePlayerMovement(event) => Ok(event.players_in_room),
        }?;
        Ok((format!("{}\n", message), recipients))
    }

    fn evt_move_to_room(&self, event: PlayerMoveRoom) -> Result<Vec<String>, ProtocolError> {
        let mut to_lst_player = Vec::new();
        if let Some(next_room_id) = event.to_room {
            to_lst_player = self.get_players_in(&next_room_id);
            let idx_player = to_lst_player
                .iter()
                .position(|p| *p == event.player_name)
                .ok_or(ProtocolError::internal("Err player are not in next room"))?;
            to_lst_player.remove(idx_player);
        }
        Ok(to_lst_player)
    }

    fn evt_group_update_leader(
        &self,
        event: GroupUpdateLeader,
    ) -> Result<Vec<String>, ProtocolError> {
        let lst_players = self
            .groups_state
            .get(&event.group_name)
            .ok_or(ProtocolError::internal(&format!(
                "Err group not found group={}\n",
                event.group_name
            )))?
            .members
            .clone();
        Ok(lst_players)
    }

    fn evt_group_join(&self, event: GroupJoin) -> Result<Vec<String>, ProtocolError> {
        let lst_players = &self
            .groups_state
            .get(&event.group_name)
            .ok_or(ProtocolError::internal("Err group unknown."))?
            .members;
        let mut recipients = Vec::new();
        for player in lst_players {
            if *player == event.player_name {
                continue;
            }
            recipients.push(player.to_string());
        }
        Ok(recipients)
    }

    fn evt_group_leave(&self, event: GroupLeave) -> Result<Vec<String>, ProtocolError> {
        let lst_players = &self
            .groups_state
            .get(&event.group_name)
            .ok_or(ProtocolError::internal("Err group unknown."))?
            .members;
        let mut recipients = Vec::new();
        for player in lst_players {
            if *player == event.player_name {
                continue;
            }
            recipients.push(player.to_string());
        }
        Ok(recipients)
    }
}
