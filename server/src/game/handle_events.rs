use crate::game::struct_world_data::WorldData;
use shared::protocol::{GroupInvite, GroupJoin, GroupLeave, ServerEvent};
use std::collections::HashMap;

// TODO
impl WorldData {
    pub fn encode_event(&self, event: ServerEvent) -> Result<HashMap<String, String>, String> {
        let message = match event {
            ServerEvent::EventGroupInvite(event) => self.evt_group_invite(event),
            ServerEvent::EventGroupJoin(event) => self.evt_group_join(event),
            ServerEvent::EventGroupLeave(event) => self.evt_group_leave(event),
            // ServerEvent::EventMoveRoom(event),
            _ => Err("Err event unknown".to_string())
        };
        match message {
            Ok(result) => return Ok(result),
            Err(error) => return Err(error)
        }
    }

    fn evt_group_invite(&self, event: GroupInvite) -> Result<HashMap<String, String>, String> {
        let mut messages: HashMap<String, String> = HashMap::new();
        let message = format!("EVT GROUP INVITE group={}\n", event.group_name);
        messages.insert(event.to_name, message);
        Ok(messages)
    }

    fn evt_group_join(&self, event: GroupJoin) -> Result<HashMap<String, String>, String> {
        let lst_players = &self.groups_state.get(&event.group_name)
        .ok_or("Err group unknown.")?.members;
        let message = format!("{} join the group.\n", event.player_name.clone());
        let mut messages: HashMap<String, String> = HashMap::new();
        for player in lst_players {
            messages.insert(player.to_string(), message.clone());
        }
        Ok(messages)
    }

    fn evt_group_leave(&self, event: GroupLeave) -> Result<HashMap<String, String>, String> {
        let mut messages: HashMap<String,String> = HashMap::new();
        let lst_players = &self.groups_state.get(&event.group_name)
        .ok_or("Err group unknown.")?.members;
        let message = format!("{} leave the group.\n", event.player_name.clone());
        for player in lst_players {
            messages.insert(player.to_string(), message.clone());
        }
        Ok(messages)
    }
}