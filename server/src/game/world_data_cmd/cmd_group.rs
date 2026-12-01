use super::super::struct_group::Group;
use super::super::struct_world_data::WorldData;
use crate::protocol::struct_commands::Command;
use shared::protocol::ProtocolError;
use shared::protocol::{
    CommandValue, GroupInvite, GroupJoin, GroupLeave, GroupUpdateLeader, ServerEvent,
};

impl WorldData {
    pub fn cmd_group(
        &mut self,
        command: &mut Command,
    ) -> Result<(CommandValue, Option<Vec<ServerEvent>>), ProtocolError> {
        if command.parameters.is_empty() || command.parameters.len() > 3 {
            return Err(ProtocolError::InvalidArguments);
        }
        let result = match command.parameters[0].to_uppercase().as_str() {
            "CREATE" => self.cmd_group_create(command),
            "INVITE" => self.cmd_group_invite(command),
            "JOIN" => self.cmd_group_join(command),
            "LEAVE" => self.cmd_group_leave(command),
            _ => Err(ProtocolError::InvalidCommand),
        };
        match result {
            Ok(result) => Ok(result),
            Err(message) => Err(message),
        }
    }

    pub fn cmd_group_leave(
        &mut self,
        command: &mut Command,
    ) -> Result<(CommandValue, Option<Vec<ServerEvent>>), ProtocolError> {
        if command.parameters.len() != 1 {
            return Err(ProtocolError::InvalidArguments);
        }
        let WorldData {
            players_state,
            groups_state,
            ..
        } = self;
        let player = players_state
            .get_mut(&command.username)
            .ok_or(ProtocolError::PlayerNotFound)?;
        let tmp_group_name = player.get_group();
        if tmp_group_name.is_none() {
            return Err(ProtocolError::NotInGroup);
        }
        let group_name = tmp_group_name.unwrap();
        let group = groups_state
            .get_mut(&group_name)
            .ok_or(ProtocolError::GroupNotFound)?;
        let index = group
            .members
            .iter()
            .position(|name| *name == player.get_name())
            .ok_or(ProtocolError::NotInGroup)?;
        player.set_group("");
        group.members.remove(index);
        let mut events = Vec::new();
        let event = ServerEvent::GroupLeave(GroupLeave {
            group_name: group_name.to_string(),
            player_name: player.get_name(),
        });
        events.push(event);
        if group.members.is_empty() {
            self.groups_state.remove(&group_name);
            return Ok((CommandValue::GroupLeaveValue, None));
        } else if !group.members.contains(&group_name) {
            let new_leader = group.members[0].clone();
            group.leader = new_leader.clone();
            group.group_name = new_leader.clone();
            events[0] = ServerEvent::GroupLeave(GroupLeave {
                group_name: new_leader.clone(),
                player_name: command.username.clone(),
            });
            for player in group.members.clone() {
                let p = self
                    .players_state
                    .get_mut(&player)
                    .ok_or(ProtocolError::internal("Err player unknown\n"))?;
                p.set_group(&group.group_name.clone());
            }

            let event = ServerEvent::GroupNewLeader(GroupUpdateLeader {
                group_name: group.group_name.clone(),
            });
            let group = self
                .groups_state
                .remove(&group_name)
                .ok_or(ProtocolError::internal("Error group unknown for remove\n"))?;
            self.groups_state.insert(group.group_name.clone(), group);
            events.push(event);
        }
        Ok((CommandValue::GroupLeaveValue, Some(events)))
    }

    pub fn cmd_group_join(
        &mut self,
        command: &Command,
    ) -> Result<(CommandValue, Option<Vec<ServerEvent>>), ProtocolError> {
        if command.parameters.len() != 2 {
            return Err(ProtocolError::InvalidArguments);
        }
        let player = self
            .players_state
            .get_mut(&command.username)
            .ok_or(ProtocolError::internal("Err username unknown\n"))?;
        if player.get_group().is_some() {
            return Err(ProtocolError::AlreadyInGroup);
        }
        let group_name = command.parameters[1].clone();
        let group = self
            .groups_state
            .get_mut(&group_name)
            .ok_or(ProtocolError::GroupNotFound)?;
        let index = group
            .invitations
            .iter()
            .position(|name| *name == player.get_name())
            .ok_or(ProtocolError::NotInvited)?;
        player.set_group(&group_name);
        group.members.push(player.get_name());
        group.invitations.remove(index);
        let mut events = Vec::new();
        let event = ServerEvent::GroupJoin(GroupJoin {
            group_name: group_name.clone(),
            player_name: player.get_name(),
        });
        events.push(event);
        Ok((CommandValue::GroupJoinValue(group_name), Some(events)))
    }

    pub fn cmd_group_invite(
        &mut self,
        command: &Command,
    ) -> Result<(CommandValue, Option<Vec<ServerEvent>>), ProtocolError> {
        if command.parameters.len() != 2 {
            return Err(ProtocolError::InvalidArguments);
        }
        let target = self
            .players_state
            .get(&command.parameters[1])
            .ok_or(ProtocolError::PlayerNotFound)?;
        let player = self
            .players_state
            .get(&command.username)
            .ok_or(ProtocolError::internal("Err username unknown\n"))?;
        let group_name = player.get_group().ok_or(ProtocolError::NotInGroup)?;
        let target_group = target.get_group();
        if target_group.is_none() {
            let group = self
                .groups_state
                .get_mut(&group_name)
                .ok_or("Err group unknown.\n")
                .unwrap();
            group.invitations.push(target.get_name());
            let mut events = Vec::new();
            let grp_invit = GroupInvite {
                group_name: group_name.to_string(),
                from_name: player.get_name(),
                to_name: target.get_name(),
            };
            let event = ServerEvent::GroupInvite(grp_invit.clone());
            events.push(event);
            let event_invited = ServerEvent::GroupInvited(grp_invit.clone());
            events.push(event_invited);
            Ok((CommandValue::GroupInviteValue, Some(events)))
        } else {
            Err(ProtocolError::AlreadyInGroup)
        }
    }

    pub fn cmd_group_create(
        &mut self,
        command: &Command,
    ) -> Result<(CommandValue, Option<Vec<ServerEvent>>), ProtocolError> {
        if command.parameters.len() != 1 {
            return Err(ProtocolError::InvalidArguments);
        }
        let mut lst_members = Vec::new();
        lst_members.push(command.username.clone());
        let group_name = command.username.clone();
        if self.groups_state.keys().any(|k| *k == group_name) {
            return Err(ProtocolError::AlreadyInGroup);
        }
        if let Some(player) = self.players_state.get_mut(&command.username) {
            if player.get_group().is_some() {
                return Err(ProtocolError::AlreadyInGroup);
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
        Ok((CommandValue::GroupCreateValue(group_name), None))
    }

    // pub fn get_mut_cmd_group_leave(&mut self, player_name: String) -> Result<(&mut Entity, &mut Group), ProtocolError>{
    //     let WorldData {
    //         players_state,
    //         groups_state,
    //         ..
    //     } = self;
    //     let player = players_state.get_mut(&player_name)
    //     .ok_or(ProtocolError::PlayerNotFound)?;
    //     let group_name = player.get_group()
    //     .ok_or(ProtocolError::NotInGroup)?;
    //     let group = groups_state.get_mut(group_name)
    //     .ok_or(ProtocolError::GroupNotFound)?;
    //     Ok((player, group))
    // }
}
