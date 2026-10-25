use shared::protocol::{ChatMessage, CommandResult, CommandValue, ProtocolError, ServerEvent};
use crate::protocol::struct_commands::Command;
use crate::game::struct_world_data::WorldData;


impl WorldData {
    pub fn cmd_chat(
        &mut self,
        command: &mut Command
    ) -> Result<(CommandValue, Option<Vec<ServerEvent>>), String> {
        if command.parameters.len() != 2 {
            return Err("Error parameter for cmd CHAT\n".to_string())
        }
        let result = match command.parameters[0].as_str() {
            "GLOBAL" => self.cmd_chat_global(command),
            "ROOM" => self.cmd_chat_room(command),
            "GROUP" => self.cmd_chat_group(command),
            _ => return Err("ERR invalid scope".to_string())

        };
        match result {
            Ok(result) => Ok(result),
            Err(message) => Err(message)
        } 
    }

    pub fn cmd_chat_group(
        &mut self,
        command: &mut Command
    ) -> Result<(CommandValue, Option<Vec<ServerEvent>>), String> {
        let scope = command.parameters[0].clone();
        let message = command.parameters[1].clone();
        let from = command.username.clone();

        let cmd_value = CommandValue::ChatValue("OK\n".to_string());
        let mut events = Vec::new();
        let player = self
        .players_state
        .get(&from)
        .ok_or("Err player unknown\n".to_string())?;
        let group_name = player
        .get_group()
        .ok_or("ERR player are not in a group\n".to_string())?;
        let group = self.groups_state.get(group_name)
        .ok_or("ERR group unknown\n".to_string())?;
        for name in group.members.clone() {
            println!("{}", name);
            let chat_msg = ChatMessage {
                from:from.clone(),
                to:name.clone(),
                scope:scope.clone(),
                message:message.clone()
            };
            let event = ServerEvent::EventChat(chat_msg);
            events.push(event);
        }
        Ok((cmd_value, Some(events)))
    }

    pub fn cmd_chat_room(
        &mut self,
        command: &mut Command
    ) -> Result<(CommandValue, Option<Vec<ServerEvent>>), String> {
        let scope = command.parameters[0].clone();
        let message = command.parameters[1].clone();
        let from = command.username.clone();

        let cmd_value = CommandValue::ChatValue("OK\n".to_string());
        let mut events = Vec::new();
        let player = self.players_state.get(&from)
        .ok_or("Err player unknown")?;
        let room_name = player.get_location();
        let players_name = self.get_room_players(room_name.as_ref());
        for name in players_name {
            let chat_msg = ChatMessage {
                from: from.clone(),
                to:name.clone(),
                scope:scope.clone(),
                message:message.clone()
            };
            let event = ServerEvent::EventChat(chat_msg);
            events.push(event);
        }
        Ok((cmd_value, Some(events)))

    }

    pub fn cmd_chat_global(
        &mut self,
        command: &mut Command
    ) -> Result<(CommandValue, Option<Vec<ServerEvent>>), String> {
        let scope = command.parameters[0].clone();
        let message = command.parameters[1].clone();
        let from = command.username.clone();

        let cmd_value = CommandValue::ChatValue("OK\n".to_string());
        let mut events = Vec::new();
        let players_name: Vec<String> = self.players_state.keys().cloned().collect();
        for name in players_name {
            let chat_msg = ChatMessage {
                from:from.clone(),
                to:name.clone(),
                scope:scope.clone(),
                message:message.clone()
            };
            let event = ServerEvent::EventChat(chat_msg);
            events.push(event)
        }
        Ok((cmd_value, Some(events)))
    }
}