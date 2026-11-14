use std::collections::HashMap;
use shared::protocol::{CommandValue, ProtocolError, ServerEvent};
use crate::game::struct_item::{ConsumableItem, EquipementItem, ItemType, Item};
use crate::game::struct_player::Entity;
use crate::protocol::struct_commands::Command;
use crate::game::struct_world_data::WorldData;


// cmd_use => USE id_item id_target

impl WorldData {
    pub fn cmd_use(
        &mut self,
        command: &mut Command
    ) -> Result<(CommandValue, Option<Vec<ServerEvent>>), ProtocolError> {
        if command.parameters.len() != 2 {
            return  Err(ProtocolError::InvalidArguments);
        }
        let item_id = command.parameters[0].clone();
        let target_id = command.parameters[1].clone();
        let item = self.items.get(&item_id)
        .ok_or(ProtocolError::ItemNotFound)?
        .clone();
        let player_name = command.username.clone();
        let (player, target) = self.get_two_entities_mut(&player_name, &target_id)?;

        let result = match item.item_type.clone() {
            ItemType::Equipement(_) => {
                // self.cmd_use_equipement(&equipement, player)?
                Self::cmd_use_equipement(item_id, player)
            }
            ItemType::Consumable(_) => {
                // self.cmd_use_consumable(&consumable, player, target)?
                // let mut item = player.get_mut_inventory().get_mut_item(item_id.clone())?;
                Self::cmd_use_consumable(item.id.clone(),player, target)
            },
            _ => return Err(ProtocolError::ItemNotUsable)
        }?;
        Ok(result)
    }

    // TODO: Verifier la quantite et tout ce qui s'en suit
    pub fn cmd_use_consumable(
        item_id: String,
        // item: &mut ConsumableItem,
        player: &mut Entity,
        target: Option<&mut Entity>
    ) -> Result<(CommandValue, Option<Vec<ServerEvent>>), ProtocolError> {
        player.remove_inventory(item_id.clone())?;
        let player_state = player.get_state();
        let mut events = Vec::new();
        let event_p = ServerEvent::UpdatePlayerState(player_state);
        events.push(event_p);
        if let Some(targ) = target {
            let target_state = targ.get_state();
            let event_t = ServerEvent::UpdatePlayerState(target_state);
            events.push(event_t);
        }
        let response = format!("OK USE {}\n", item_id.clone());
        let mut_item = player.get_mut_inventory().get_mut_item(item_id.clone())?;
        if let ItemType::Consumable(consum) = &mut mut_item.item_type.clone() {
            consum.amont -=1;
        }
        Ok((CommandValue::UseValue(response), Some(events)))
        // if player.get_name() != target.get_name() {
        //     let events = vec![event_p, event_t];

        //     return Ok((CommandValue::UseValue(response), Some(events)))
        // }
        // else {
        //     let events = vec![event_p];
        //     let mut_item = player.get_mut_inventory().get_mut_item(item_id.clone())?;
        //     if let ItemType::Consumable(consum) = &mut mut_item.item_type.clone() {
        //         consum.amont -=1;
        //     }
        //     return Ok((CommandValue::UseValue(response), Some(events)))
        // }
    }

    pub fn cmd_use_equipement(
        item_id: String,
        player: &mut Entity,
    ) -> Result<(CommandValue, Option<Vec<ServerEvent>>), ProtocolError> {


        let item = player.get_inventory().get_item(item_id.clone())?;
        if let ItemType::Equipement(equipement) = item.item_type.clone() {
            if equipement.equiped {
                player.equipement_remove(equipement.body_part.clone());
            }
            else {
                player.equipement_remove(equipement.body_part.clone());
                player.equipement_add(item_id.clone(), &equipement);
            }
        }
        let mut_item = player.get_mut_inventory().get_mut_item(item_id.clone())?;
        if let ItemType::Equipement(equipement) = &mut mut_item.item_type {
            equipement.equiped = !equipement.equiped
        }
        let new_hp = player.get_hp()?;
        if new_hp.clone() < 1 {
            let mut set_hp = HashMap::new();
            set_hp.insert("hp".to_string(), 1);
            player.set_stats(set_hp);
        }
        let response = format!("OK USE {}\n", item_id.clone());
        let player_state = player.get_state();
        let event = ServerEvent::UpdatePlayerState(player_state);
        let events = vec![event];
        Ok((CommandValue::UseValue(response), Some(events)))
    }
}