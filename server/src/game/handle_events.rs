use crate::game::struct_world_data::WorldData;
use shared::protocol::{
    GroupJoin, GroupLeave, GroupUpdateLeader, PlayerMoveRoom, ProtocolError,
    ServerEvent,
};

impl WorldData {
    pub fn encode_event(
        &self,
        event: ServerEvent,
    ) -> Result<(String, Vec<String>), ProtocolError> {
        let message = event
            .to_response()
            .map_err(|e| ProtocolError::internal(&e.to_string()))?;
        let recipients = match event {
            ServerEvent::GroupInvite(event) => Ok(vec![event.to_name]),
            ServerEvent::GroupInvited(event) => {
                let group = self
                    .groups_state
                    .get(&event.group_name)
                    .ok_or(ProtocolError::GroupNotFound)?;
                let members = group.members.clone();
                Ok(members)
            }
            ServerEvent::GroupJoin(event) => self.evt_group_join(event),
            ServerEvent::GroupLeave(event) => self.evt_group_leave(event),
            ServerEvent::GroupNewLeader(event) => {
                self.evt_group_update_leader(event)
            }
            ServerEvent::RoomEnter(event) => self.evt_move_to_room(event),
            ServerEvent::RoomLeave(event) => {
                Ok(self.get_room_players(&event.from_room))
            }
            ServerEvent::UpdateRoom(event) => {
                let lst_player = event
                    .players_coord
                    .iter()
                    .map(|(name, _)| name.clone())
                    .collect();
                Ok(lst_player)
            }
            ServerEvent::UpdateInventory(event) => Ok(vec![event.player_name]),
            ServerEvent::Chat(event) => Ok(vec![event.to]),
            ServerEvent::InitFight(event) => Ok(event.players_in_room),
            ServerEvent::JoinFight(event) => Ok(event.players),
            ServerEvent::UpdateQuests(event) => Ok(vec![event.player_name]),
            ServerEvent::UpdateFight(event) => {
                let players = self.get_player_in_fight(&event.id)?;
                Ok(players)
            }
            ServerEvent::EndFight(winner_map) => {
                Ok(vec![winner_map.keys().clone()])
            }
        }?;
        Ok((format!("{}\n", message), recipients))
    }

    fn evt_move_to_room(
        &self,
        event: PlayerMoveRoom,
    ) -> Result<Vec<String>, ProtocolError> {
        let mut to_lst_player = self.get_room_players(&event.to_room);
        let idx_player = to_lst_player
            .iter()
            .position(|p| p.to_string() == event.player_name)
            .ok_or(ProtocolError::internal(
                "Err player are not in next room",
            ))?;
        to_lst_player.remove(idx_player);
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

    fn evt_group_join(
        &self,
        event: GroupJoin,
    ) -> Result<Vec<String>, ProtocolError> {
        let lst_players = &self
            .groups_state
            .get(&event.group_name)
            .ok_or(ProtocolError::internal("Err group unknown."))?
            .members;
        let mut recipients = Vec::new();
        for player in lst_players {
            if player.to_string() == event.player_name {
                continue;
            }
            recipients.push(player.to_string());
        }
        Ok(recipients)
    }

    fn evt_group_leave(
        &self,
        event: GroupLeave,
    ) -> Result<Vec<String>, ProtocolError> {
        let lst_players = &self
            .groups_state
            .get(&event.group_name)
            .ok_or(ProtocolError::internal("Err group unknown."))?
            .members;
        let mut recipients = Vec::new();
        for player in lst_players {
            if player.to_string() == event.player_name {
                continue;
            }
            recipients.push(player.to_string());
        }
        Ok(recipients)
    }
}
