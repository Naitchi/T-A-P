use std::collections::HashMap;
use shared::protocol::{CommandValue, ProtocolError, ServerEvent};
use crate::game::struct_item::{ConsumableItem, EquipementItem, ItemType};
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
        let item = self
        .items
        .get(&item_id)
        .cloned()
        .ok_or(ProtocolError::ItemNotFound)?;
        // let player = self.get_entity_mut(&command.username)?;
        let target_id = command.parameters[1].clone();
        let player_name = command.username.clone();
        let (player, target) = self.get_two_entities_mut(&player_name, &target_id)?;
        // let target = self.get_entity_mut(&target_id)?;
        // if target.get_location_id() != player.get_location_id() {
        //     return Err(ProtocolError::TargetNotFound);
        // }

        let equipements_player: Vec<String> = player
        .get_equipement()
        .values()
        .map(|e|e.id.clone())
        .collect();
        if !player.get_inventory().check_in(item_id.clone())
            && !equipements_player.contains(&item_id){
            return Err(ProtocolError::ItemNotInInventory)
        }
        let result = match item.item_type {
            ItemType::Equipement(equipement) => {
                // self.cmd_use_equipement(&equipement, player)?
                Self::cmd_use_equipement(&equipement, player)
            }
            ItemType::Consumable(consumable) => {
                // self.cmd_use_consumable(&consumable, player, target)?
                Self::cmd_use_consumable(&consumable, player, target)
            }
        }?;
        Ok(result)
    }

    pub fn cmd_use_consumable(
        item: &ConsumableItem,
        player: &mut Entity,
        target: &mut Entity
    ) -> Result<(CommandValue, Option<Vec<ServerEvent>>), ProtocolError> {
        player.remove_inventory(item.id.clone())?;
        let response = format!("OK USE {}\n", item.id);
        let player_state = player.get_state();
        let event_p = ServerEvent::UpdatePlayerState(player_state);
        let target_state = target.get_state();
        let event_t = ServerEvent::UpdatePlayerState(target_state);
        if player.get_name() != target.get_name() {
            let events = vec![event_p, event_t];
            return Ok((CommandValue::UseValue(response), Some(events)))
        }
        else {
            let events = vec![event_p];
            return Ok((CommandValue::UseValue(response), Some(events)))
        }
    }

    pub fn cmd_use_equipement(
        item: &EquipementItem,
        player: &mut Entity,
    ) -> Result<(CommandValue, Option<Vec<ServerEvent>>), ProtocolError> {
        if player.get_inventory().check_in(item.id.clone()) {
            player.equipement_remove(item.body_part.clone());
            player.equipement_add(item);
        }
        else {
            player.equipement_remove(item.body_part.clone());
        }
        let stats = player.get_stats();
        let new_hp = stats
        .get("hp")
        .ok_or(ProtocolError::internal("Err stats hp not found"))?;
        if new_hp.clone() < 1 {
            let mut set_hp = HashMap::new();
            set_hp.insert("hp".to_string(), 1);
            player.set_stats(set_hp);
        }
        let response = format!("OK USE {}\n", item.id);
        let player_state = player.get_state();
        let event = ServerEvent::UpdatePlayerState(player_state);
        let events = vec![event];
        Ok((CommandValue::UseValue(response), Some(events)))
    }
}