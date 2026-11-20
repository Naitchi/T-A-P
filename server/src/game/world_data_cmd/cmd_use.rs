use crate::game::struct_item::ItemType;
use crate::game::struct_player::Entity;
use crate::game::struct_world_data::WorldData;
use crate::protocol::struct_commands::Command;
use shared::protocol::{CommandValue, ProtocolError, ServerEvent};
use std::collections::HashMap;

// cmd_use => USE id_item id_target

impl WorldData {
    pub fn cmd_use(
        &mut self,
        command: &mut Command,
    ) -> Result<(CommandValue, Option<Vec<ServerEvent>>), ProtocolError> {
        if command.parameters.len() != 2 {
            return Err(ProtocolError::InvalidArguments);
        }
        let item_id = command.parameters[0].clone();
        let target_id = command.parameters[1].clone();
        let item = self
            .items
            .get(&item_id)
            .ok_or(ProtocolError::ItemNotFound)?
            .clone();
        let player_name = command.username.clone();
        let (player, target) = self.get_two_entities_mut(&player_name, &target_id)?;

        let result = match item.item_type.clone() {
            ItemType::Equipement(_) => {
                if target_id != player_name {
                    return Err(ProtocolError::InvalidTarget);
                }
                Self::cmd_use_equipement(item_id, player)
            }
            ItemType::Consumable(_) => {
                if let Some(ref targ) = target {
                    if targ.get_location_id() != player.get_location_id() {
                        return Err(ProtocolError::TargetNotFound);
                    }
                }
                Self::cmd_use_consumable(item.id.clone(), player, target)
            }
            _ => return Err(ProtocolError::ItemNotUsable),
        }?;
        Ok(result)
    }

    // TODO: Verifier la quantite et tout ce qui s'en suit
    pub fn cmd_use_consumable(
        item_id: String,
        player: &mut Entity,
        target: Option<&mut Entity>,
    ) -> Result<(CommandValue, Option<Vec<ServerEvent>>), ProtocolError> {
        let item = player.get_inventory().get_item(item_id.clone())?;
        if let ItemType::Consumable(consum) = item.item_type.clone() {
            let mod_stat = consum.get_mod_stats();
            player.apply_mod_stats(&mod_stat)?;
        }
        let mut_item = player.get_mut_inventory().get_mut_item(item_id.clone())?;
        if let ItemType::Consumable(consum) = &mut mut_item.item_type {
            consum.amont -= 1;
            if consum.amont == 0 {
                let _ = player.get_mut_inventory().remove_item(item_id.clone());
            }
        }
        let player_state = player.get_state();
        let mut events = Vec::new();
        let event_p = ServerEvent::UpdatePlayerState(player_state);
        events.push(event_p);
        if let Some(targ) = target {
            let target_state = targ.get_state();
            let event_t = ServerEvent::UpdatePlayerState(target_state);
            events.push(event_t);
        }
        let response = format!("{}", item_id.clone());

        Ok((CommandValue::UseValue(response), Some(events)))
    }

    pub fn cmd_use_equipement(
        item_id: String,
        player: &mut Entity,
    ) -> Result<(CommandValue, Option<Vec<ServerEvent>>), ProtocolError> {
        if player.is_fighting() {
            return Err(ProtocolError::ItemNotUsable);
        }
        let item = player.get_inventory().get_item(item_id.clone())?;
        if let ItemType::Equipement(equipement) = item.item_type.clone() {
            if equipement.equiped {
                let _ = player.equipement_remove(equipement.body_part.clone());
            } else {
                let _ = player.equipement_remove(equipement.body_part.clone());
                let _ = player.equipement_add(item_id.clone(), &equipement);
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
        let response = format!("{}\n", item_id.clone());
        let player_state = player.get_state();
        let event = ServerEvent::UpdatePlayerState(player_state);
        let events = vec![event];
        Ok((CommandValue::UseValue(response), Some(events)))
    }
}
