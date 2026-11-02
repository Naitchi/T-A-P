use super::super::struct_group::Group;
use super::super::struct_world_data::WorldData;
use crate::protocol::struct_commands::Command;
use shared::protocol::{
    CommandValue, GroupInvite, GroupJoin, GroupLeave, GroupUpdateLeader, ServerEvent,
};

impl WorldData {
    pub fn cmd_group(
        &mut self,
        command: &mut Command,
    ) -> Result<(CommandValue, Option<Vec<ServerEvent>>), String> {
        if command.parameters.len() < 1 || command.parameters.len() > 3 {
            return Ok((
                CommandValue::GameError("Invalid argument for command GROUP\n".to_string()),
                None,
            ));
        }
        println!("{}", format!("{:?}", command.parameters));
        let result = match command.parameters[0].as_str() {
            "CREATE" => self.cmd_group_create(command),
            "INVITE" => self.cmd_group_invite(command),
            "JOIN" => self.cmd_group_join(command),
            "LEAVE" => self.cmd_group_leave(command),
            _ => Err("Error command unknown \n".to_string()),
        };
        match result {
            Ok(result) => Ok(result),
            Err(message) => Err(message),
        }
    }

    pub fn cmd_group_leave(
        &mut self,
        command: &mut Command,
    ) -> Result<(CommandValue, Option<Vec<ServerEvent>>), String> {
        if command.parameters.len() != 1 {
            return Ok((
                CommandValue::GameError("Invalid argument for command GROUP LEAVE\n".to_string()),
                None,
            ));
        }
        let player = self
            .players_state
            .get_mut(&command.username)
            .ok_or("Err username unknown\n")?;
        let group_name = &player
            .get_group()
            .ok_or("Err you are not in a group\n")?
            .to_string();
        let group = self
            .groups_state
            .get_mut(group_name)
            .ok_or("Err group unknown\n")?;
        let index = group
            .members
            .iter()
            .position(|name| *name == player.get_name())
            .ok_or("Err you are not in a group\n")?;
        player.set_group("");
        group.members.remove(index);
        let mut events = Vec::new();
        let event = ServerEvent::EventGroupLeave(GroupLeave {
            group_name: group_name.to_string(),
            player_name: player.get_name(),
        });
        events.push(event);
        if group.members.len() == 0 {
            self.groups_state.remove(group_name);
            return Ok((CommandValue::GroupLeaveValue("OK\n".to_string()), None));
        } else if !group.members.contains(group_name) {
            println!("group members = {:#?}", group.members.clone());
            let new_leader = group.members[0].clone();
            group.leader = new_leader.clone();
            group.group_name = new_leader.clone();
            for player in group.members.clone() {
                let p = self
                    .players_state
                    .get_mut(&player)
                    .ok_or("Err player unknown\n")?;
                p.set_group(&group.group_name.clone());
            }

            let event = ServerEvent::EventGroupNewLeader(GroupUpdateLeader {
                group_name: group.group_name.clone(),
            });
            let group = self
                .groups_state
                .remove(group_name)
                .ok_or("Error group unknown for remove\n")?;
            self.groups_state.insert(group.group_name.clone(), group);
            events.push(event);
        }
        return Ok((
            CommandValue::GroupLeaveValue("OK\n".to_string()),
            Some(events),
        ));
    }

    pub fn cmd_group_join(
        &mut self,
        command: &Command,
    ) -> Result<(CommandValue, Option<Vec<ServerEvent>>), String> {
        if command.parameters.len() != 2 {
            return Ok((
                CommandValue::GameError("Invalid argument for command GROUP JOIN\n".to_string()),
                None,
            ));
        }
        let player = self
            .players_state
            .get_mut(&command.username)
            .ok_or("Err username unknown\n")?;
        let group_name = command.parameters[1].clone();
        let group = self
            .groups_state
            .get_mut(&group_name)
            .ok_or("Err group name unknown\n")?;
        let index = group
            .invitations
            .iter()
            .position(|name| *name == player.get_name())
            .ok_or("Err you are not invited\n")?;
        player.set_group(&group_name);
        group.members.push(player.get_name());
        group.invitations.remove(index);
        let mut events = Vec::new();
        let event = ServerEvent::EventGroupJoin(GroupJoin {
            group_name: group_name.clone(),
            player_name: player.get_name(),
        });
        events.push(event);
        return Ok((
            CommandValue::GroupJoinValue(format!("OK group={}\n", group_name)),
            Some(events),
        ));
    }

    pub fn cmd_group_invite(
        &mut self,
        command: &Command,
    ) -> Result<(CommandValue, Option<Vec<ServerEvent>>), String> {
        if command.parameters.len() != 2 {
            return Ok((
                CommandValue::GameError("Invalid argument for command GROUP INVITE\n".to_string()),
                None,
            ));
        }
        let target = self
            .players_state
            .get(&command.parameters[1])
            .ok_or("Err target unknown\n")?;
        let player = self
            .players_state
            .get(&command.username)
            .ok_or("Err username unknown\n")?;
        let group_name = player.get_group().ok_or("Err you are not in a group\n")?;
        let target_group = target.get_group();
        if target_group.is_none() {
            let group = self
                .groups_state
                .get_mut(group_name)
                .ok_or("Err group unknown.\n")
                .unwrap();
            group.invitations.push(target.get_name());
            let mut events = Vec::new();
            let event = ServerEvent::EventGroupInvite(GroupInvite {
                group_name: group_name.to_string(),
                from_name: player.get_name(),
                to_name: target.get_name(),
            });
            events.push(event);
            return Ok((
                CommandValue::GroupInviteValue("OK\n".to_string()),
                Some(events),
            ));
        } else {
            return Err("Err target are already in a group\n".to_string());
        }
    }

    pub fn cmd_group_create(
        &mut self,
        command: &Command,
    ) -> Result<(CommandValue, Option<Vec<ServerEvent>>), String> {
        if command.parameters.len() != 1 {
            return Ok((
                CommandValue::GameError("Invalid argument for command GROUP CREATE\n".to_string()),
                None,
            ));
        }
        let mut lst_members = Vec::new();
        lst_members.push(command.username.clone());
        let group_name = command.username.clone();
        if self.groups_state.keys().any(|k| *k == group_name) {
            return Err("Err groupe name already exist.".to_string());
        }
        if let Some(player) = self.players_state.get_mut(&command.username) {
            if let Some(group) = player.get_group().as_ref() {
                return Err(format!("Err player already in a group {}", group));
            } else {
                player.set_group(group_name.as_ref());
                let group = Group {
                    group_name: group_name.clone(),
                    leader: command.username.clone(),
                    members: lst_members,
                    invitations: Vec::new(),
                };
                self.groups_state.insert(group_name.clone(), group);
            }
        }
        return Ok((
            CommandValue::GroupCreateValue(format!("OK group={}\n", group_name)),
            None,
        ));
    }
}
