use crate::game::struct_item::{ItemType, reverse_stats_mod};
use crate::game::struct_world_data::WorldData;
use crate::protocol::struct_commands::Command;
use shared::protocol::{CommandValue, ProtocolError, ServerEvent};
use crate::game::struct_player::Entity;
use crate::game::struct_item::Item;


// USE CONSUM consumable_id target_id
// USE EQUIP equipement_id


impl WorldData {
    pub fn cmd_use(
        &mut self,
        command: &mut Command,
    ) -> Result<(CommandValue, Option<Vec<ServerEvent>>), ProtocolError> {
        if command.parameters.len() < 2 || command.parameters.len() > 3 {
            return Err(ProtocolError::InvalidArguments);
        }
        let result = match command.parameters[0].as_str() {
            "CONSUM" => self.cmd_use_consum(command),
            "EQUIP" => self.cmd_use_equip(command),
            _ => return Err(ProtocolError::InvalidArguments)
        };
        result
    }

    // pub fn cmd_use_equip(
    //     &mut self,
    //     command: &mut Command
    // ) -> Result<(CommandValue, Option<Vec<ServerEvent>>), ProtocolError> {
    //     let (player, item, old_item) = self.get_mut_cmd_use_equip(&command.username, &command.parameters[1])?;
    //     if let ItemType::Equipement(equipement) = &mut item.item_type {
    //         let mod_stat = equipement.get_mod_stats();
    //         equipement.equiped = !equipement.equiped;
    //         if let Some(old_i) = old_item {
    //             let _ = player.equipement_remove(equipement.body_part.clone());
    //             if let ItemType::Equipement(old_equip) = &mut old_i.item_type {
    //                 old_equip.equiped = !old_equip.equiped;
    //                 let reverse_old_mod = reverse_stats_mod(&old_equip.get_mod_stats());
    //                 player.apply_mod_stats(&reverse_old_mod);
    //                 player.apply_mod_stats(&mod_stat);
    //             }
    //         }
    //         else {
    //             if let ItemType::Equipement(equip) = item.item_type.clone() {
    //                 let _ = player.equipement_add(item.id.clone(), &equip);
    //                 player.apply_mod_stats(&mod_stat);
    //             }
    //         }
    //     }
    //     else {
    //         return Err(ProtocolError::internal("Error this is not a equipement"));
    //     }
    //     let mut events = Vec::new();
    //     let player_state = player.get_state();
    //     let event = ServerEvent::UpdatePlayerState(player_state);
    //     events.push(event);
    //     let response = format!("{}", item.id.clone());
    //     Ok((CommandValue::UseValue(response), Some(events)))
    // }

    // pub fn cmd_use_consum(
    //     &mut self,
    //     command: & Command
    // ) -> Result<(CommandValue, Option<Vec<ServerEvent>>), ProtocolError> {
    //     let (player, target, item) = self.get_mut_cmd_use_consum(
    //         &command.username,
    //         &command.parameters[2],
    //         &command.parameters[1])?;
    //     let mut events = Vec::new();
    //     if let ItemType::Consumable(consum) = &mut item.item_type {
    //         let mod_stat = consum.get_mod_stats();
    //         if let Some(targ) = target {
    //             targ.apply_mod_stats(&mod_stat);
    //             let target_state = targ.get_state();
    //             let event_t = ServerEvent::UpdatePlayerState(target_state);
    //             events.push(event_t);
    //         }
    //         else {
    //             player.apply_mod_stats(&mod_stat);
    //         }
    //         consum.amont -= 1;
    //         if consum.amont < 1 {
    //             let _ = player.get_mut_inventory().remove_item(item.id.clone());
    //         }
    //     }
    //     let player_state = player.get_state();
    //     let event_p = ServerEvent::UpdatePlayerState(player_state);
    //     events.push(event_p);
    //     let response = format!("{}", item.id.clone());
    //     Ok((CommandValue::UseValue(response), Some(events)))
    // }

    // pub fn get_mut_cmd_use_equip(
    //     &mut self,
    //     player_name: &str,
    //     item_id: &str
    // ) -> Result<(&mut Entity, &mut Item, Option<&mut Item>), ProtocolError> {
    //     let WorldData {
    //         players_state,
    //         items_state,
    //         ..
    //     } = self;

    //     let player = players_state.get(player_name)
    //     .ok_or(ProtocolError::PlayerNotFound)?;
    //     let item = items.get(item_id)
    //     .ok_or(ProtocolError::ItemNotFound)?;
    //     let equipements = player.get_equipement();
    //     let mut str_body_part = "".to_string();
    //     if let ItemType::Equipement(equip) = item.item_type.clone() {
    //         str_body_part = Self::body_part_to_str(equip.body_part);
    //     }
    //     let old_item = equipements.get(&str_body_part)
    //     .ok_or(ProtocolError::internal("Error body part unknown"))?;
    //     if let Some(old_item_id) = old_item {
    //         let [item, old_item] = items.get_disjoint_mut([item_id, old_item_id]);
    //         if let Some(i) = item {
    //             let mut_player = players_state.get_mut(player_name)
    //             .ok_or(ProtocolError::PlayerNotFound)?;
    //             return Ok((mut_player, i, old_item))
    //         }
    //         else {
    //             return Err(ProtocolError::ItemNotFound);
    //         }
    //     }
    //     else {
    //         let mut_player = players_state.get_mut(player_name)
    //         .ok_or(ProtocolError::PlayerNotFound)?;
    //         let mut_item = items.get_mut(item_id)
    //         .ok_or(ProtocolError::ItemNotFound)?;
    //         return Ok((mut_player, mut_item, None))
    //     }
    // }

    // pub fn get_mut_cmd_use_consum(
    //     &mut self,
    //     player_name: &str,
    //     target_name: &str,
    //     item_id: &str
    // ) -> Result<(&mut Entity, Option<&mut Entity>, &mut Item), ProtocolError> {
    //     let WorldData {
    //         players_state,
    //         pnj_state,
    //         items,
    //         ..
    //     } = self;
    //     let item = items.get_mut(item_id)
    //     .ok_or(ProtocolError::ItemNotFound)?;
    //     if player_name == target_name {
    //         let player = players_state
    //             .get_mut(player_name)
    //             .ok_or(ProtocolError::PlayerNotFound)?;
    //         return Ok((player, None, item));
    //     }
    //     if pnj_state.contains_key(target_name) {
    //         let player = players_state
    //             .get_mut(player_name)
    //             .ok_or(ProtocolError::internal("Player not found"))?;

    //         let target = pnj_state
    //             .get_mut(target_name)
    //             .ok_or(ProtocolError::TargetNotFound)?;

    //         return Ok((player, Some(target), item));
    //     }

    //     let [Some(player), Some(target)] =
    //         players_state.get_disjoint_mut([player_name, target_name])
    //     else {
    //         return Err(ProtocolError::TargetNotFound);
    //     };

    //     Ok((player, Some(target), item))
    // }
}