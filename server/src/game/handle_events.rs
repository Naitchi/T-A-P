use crate::game::struct_world_data::WorldData;
use shared::protocol::{
    ChatMessage, GroupInvite, GroupJoin, GroupLeave, GroupUpdateLeader,
    PlayerInitFight, PlayerJoinFight, PlayerMoveRoom, QuestsView, Room,
    ServerEvent, UpdateInventory,
};
use std::collections::HashMap;

// TODO
impl WorldData {
    pub fn encode_event(
        &self,
        event: ServerEvent,
    ) -> Result<HashMap<String, String>, String> {
        let message = match event {
            ServerEvent::EventGroupInvite(event) => {
                self.evt_group_invite(event)
            }
            ServerEvent::EventGroupJoin(event) => self.evt_group_join(event),
            ServerEvent::EventGroupLeave(event) => self.evt_group_leave(event),
            ServerEvent::EventGroupNewLeader(event) => {
                self.evt_group_update_leader(event)
            }
            ServerEvent::EventMoveRoom(event) => self.evt_move_room(event),
            ServerEvent::EventUpdateRoom(event) => self.evt_update_room(event),
            ServerEvent::EventUpdateInventory(event) => {
                self.evt_update_inventory(event)
            }
            ServerEvent::EventChat(event) => self.evt_chat(event),
            ServerEvent::EventInitFight(event) => self.evt_init_fight(event),
            ServerEvent::EventJoinFight(event) => self.evt_fight_join(event),
            ServerEvent::EventUpdateQuests(event) => {
                self.evt_update_quests(event)
            }
            _ => Err("Err event unknown".to_string()),
        };
        match message {
            Ok(result) => return Ok(result),
            Err(error) => return Err(error),
        }
    }

    fn evt_update_quests(
        &self,
        event: QuestsView,
    ) -> Result<HashMap<String, String>, String> {
        let quests =
            serde_json::to_string(&event).map_err(|e| e.to_string())?;
        let message = format!("EVT UPDATE QUESTS quests={}\n", quests);
        let mut result = HashMap::new();
        result.insert(event.player_name, message);
        Ok(result)
    }

    fn evt_init_fight(
        &self,
        event: PlayerInitFight,
    ) -> Result<HashMap<String, String>, String> {
        let message = format!("EVT FIGHT INIT {}\n", event.player_name);
        let mut messages = HashMap::new();
        for p in event.players_in_room.clone() {
            messages.insert(p, message.clone());
        }
        Ok(messages)
    }

    fn evt_fight_join(
        &self,
        event: PlayerJoinFight,
    ) -> Result<HashMap<String, String>, String> {
        let message = format!("EVT FIGHT JOIN {}\n", event.player_name);
        let mut messages = HashMap::new();
        for p in event.players.clone() {
            messages.insert(p, message.clone());
        }
        Ok(messages)
    }

    fn evt_chat(
        &self,
        event: ChatMessage,
    ) -> Result<HashMap<String, String>, String> {
        let mut messages: HashMap<String, String> = HashMap::new();
        let mut scope = serde_json::to_string_pretty(&event.scope)
            .map_err(|e| e.to_string())?;
        scope = scope
            .strip_prefix('"')
            .map_or(scope.clone(), |s| s.to_string());
        scope = scope
            .strip_suffix('"')
            .map_or(scope.clone(), |s| s.to_string());
        let mut from = serde_json::to_string_pretty(&event.from)
            .map_err(|e| e.to_string())?;
        from = from
            .strip_prefix('"')
            .map_or(from.clone(), |s| s.to_string());
        from = from
            .strip_suffix('"')
            .map_or(from.clone(), |s| s.to_string());
        let content = event.message;
        let message = format!("EVT {} CHAT {} {}\n", scope, from, content);
        let player_name = event.to.clone();
        messages.insert(player_name, message);
        Ok(messages)
    }

    // TODO
    fn evt_update_inventory(
        &self,
        event: UpdateInventory,
    ) -> Result<HashMap<String, String>, String> {
        let mut messages: HashMap<String, String> = HashMap::new();
        // TODO Inventoryview to str
        let inv_str =
            serde_json::to_string(&event).map_err(|e| e.to_string())?;
        let mut message = "EVT UPDATE inventory=".to_string() + &inv_str;
        message = message + "\n";
        let player_name = event.player_name.clone();
        messages.insert(player_name, message);
        Ok(messages)
    }

    fn evt_move_room(
        &self,
        event: PlayerMoveRoom,
    ) -> Result<HashMap<String, String>, String> {
        let mut messages: HashMap<String, String> = HashMap::new();
        let from_message = format!("EVT ROOM PRESENCE LEAVE\n");
        let to_message = format!("EVT ROOM PRESENCE JOIN\n");
        let from_lst_player = self.get_room_players(&event.from_room);
        let mut to_lst_player = self.get_room_players(&event.to_room);
        let idx_player = to_lst_player
            .iter()
            .position(|p| p.to_string() == event.player_name)
            .ok_or("Err player are not in next room\n".to_string())?;
        to_lst_player.remove(idx_player);
        for p in from_lst_player {
            messages.insert(p, from_message.clone());
        }
        for p in to_lst_player {
            messages.insert(p, to_message.clone());
        }
        return Ok(messages);
    }

    fn evt_group_update_leader(
        &self,
        event: GroupUpdateLeader,
    ) -> Result<HashMap<String, String>, String> {
        let mut messages = HashMap::new();
        let message =
            format!("EVT GROUP UPDATE LEADER leader={}\n", event.group_name);
        let lst_players = self
            .groups_state
            .get(&event.group_name)
            .ok_or(format!(
                "Err group not found group={}\n",
                event.group_name
            ))?
            .members
            .clone();
        for name in lst_players {
            messages.insert(name.clone(), message.clone());
        }
        Ok(messages)
    }

    fn evt_group_invite(
        &self,
        event: GroupInvite,
    ) -> Result<HashMap<String, String>, String> {
        let mut messages: HashMap<String, String> = HashMap::new();
        let message = format!("EVT GROUP INVITE {}\n", event.group_name);
        messages.insert(event.to_name, message);
        Ok(messages)
    }

    fn evt_group_join(
        &self,
        event: GroupJoin,
    ) -> Result<HashMap<String, String>, String> {
        let lst_players = &self
            .groups_state
            .get(&event.group_name)
            .ok_or("Err group unknown.")?
            .members;
        let message =
            format!("EVT GROUP JOIN {}\n", event.player_name.clone());
        let mut messages: HashMap<String, String> = HashMap::new();
        for player in lst_players {
            if player.to_string() == event.player_name {
                continue;
            }
            messages.insert(player.to_string(), message.clone());
        }
        Ok(messages)
    }

    fn evt_group_leave(
        &self,
        event: GroupLeave,
    ) -> Result<HashMap<String, String>, String> {
        let mut messages: HashMap<String, String> = HashMap::new();
        let lst_players = &self
            .groups_state
            .get(&event.group_name)
            .ok_or("Err group unknown.")?
            .members;
        let message =
            format!("EVT GROUP LEAVE {}\n", event.player_name.clone());
        for player in lst_players {
            if player.to_string() == event.player_name {
                continue;
            }
            messages.insert(player.to_string(), message.clone());
        }
        Ok(messages)
    }

    fn evt_update_room(
        &self,
        event: Room,
    ) -> Result<HashMap<String, String>, String> {
        let mut messages: HashMap<String, String> = HashMap::new();
        let mut message = "EVT UPDATE room=".to_string()
            + &serde_json::to_string(&event).map_err(|e| e.to_string())?;
        message = message + "\n";
        let lst_players = event.players.clone();
        for player in lst_players {
            messages.insert(player.to_string(), message.clone());
        }
        Ok(messages)
    }
}
