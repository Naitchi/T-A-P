use crate::game::struct_item::{ItemEffect, ItemType};
use crate::game::struct_player::Entity;
use crate::game::struct_world_data::WorldData;
use crate::protocol::struct_commands::Command;
use shared::protocol::{
    CommandValue, FightLog, FightLogAction, ProtocolError, ServerEvent,
};
use std::collections::HashMap;

pub struct ItemUse {
    pub result: (CommandValue, Option<Vec<ServerEvent>>),
    pub action: FightLogAction,
    pub effect: Option<ItemEffect>,
}

// cmd_use => USE id_item id_target

impl WorldData {
    pub fn cmd_use(
        &mut self,
        command: &mut Command,
    ) -> Result<(CommandValue, Option<Vec<ServerEvent>>), ProtocolError> {
        if command.parameters.len() != 2 {
            return Err(ProtocolError::InvalidArguments);
        }
        if self.fight_id_of(&command.username).is_some() {
            return self.use_item_in_fight(command);
        }
        let used = self.use_item_logged(command)?;
        let (value, events) = used.result;
        let mut events = events.unwrap_or_default();
        if let Ok(event) = self.update_inventory(&command.username) {
            events.push(event);
        }
        events.push(ServerEvent::ItemUsed(FightLog {
            players: vec![command.username.clone()],
            actor: command.username.clone(),
            action: used.action,
        }));
        Ok((value, Some(events)))
    }

    pub fn use_item_logged(
        &mut self,
        command: &Command,
    ) -> Result<ItemUse, ProtocolError> {
        let player_name = &command.username;
        let item_id = &command.parameters[0];
        let target_id = &command.parameters[1];
        let item = self
            .get_entity(player_name)?
            .get_inventory()
            .get_item(item_id.clone())?
            .clone();
        let is_equipement = matches!(item.item_type, ItemType::Equipement(_));
        let effect = match &item.item_type {
            ItemType::Consumable(consumable) => consumable.effect.clone(),
            _ => None,
        };
        let changed = if is_equipement {
            player_name
        } else {
            target_id
        };
        let before = self
            .get_entity(changed)
            .map(|entity| entity.get_stats())
            .unwrap_or_default();
        let result = self.use_item(command)?;
        let after = self
            .get_entity(changed)
            .map(|entity| entity.get_stats())
            .unwrap_or_default();
        let changes = stat_changes(&before, &after);
        let action = if is_equipement {
            let equiped = self
                .get_entity(player_name)?
                .get_inventory()
                .get_item(item_id.clone())
                .is_ok_and(|item| {
                    matches!(&item.item_type, ItemType::Equipement(e) if e.equiped)
                });
            if equiped {
                FightLogAction::Equip {
                    item: item.name,
                    changes,
                }
            } else {
                FightLogAction::Unequip {
                    item: item.name,
                    changes,
                }
            }
        } else {
            FightLogAction::UseItem {
                item: item.name,
                target: self.get_entity(target_id)?.get_name(),
                changes,
            }
        };
        Ok(ItemUse {
            result,
            action,
            effect,
        })
    }

    pub fn use_item(
        &mut self,
        command: &Command,
    ) -> Result<(CommandValue, Option<Vec<ServerEvent>>), ProtocolError> {
        let item_id = command.parameters[0].clone();
        let target_id = command.parameters[1].clone();
        let item = self
            .items
            .get(&item_id)
            .ok_or(ProtocolError::ItemNotFound)?
            .clone();
        let player_name = command.username.clone();
        let (player, target) =
            self.get_two_entities_mut(&player_name, &target_id)?;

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
        mut target: Option<&mut Entity>,
    ) -> Result<(CommandValue, Option<Vec<ServerEvent>>), ProtocolError> {
        let item = player.get_inventory().get_item(item_id.clone())?;
        if let ItemType::Consumable(consum) = item.item_type.clone() {
            let mut mod_stat = consum.get_mod_stats();
            if !player.is_fighting() {
                if let Some(effect) = &consum.effect {
                    *mod_stat.entry(effect.stat.clone()).or_insert(0) +=
                        effect.amount * effect.turns as i32;
                }
            }
            match target.as_mut() {
                Some(targ) => targ.apply_mod_stats(&mod_stat)?,
                None => player.apply_mod_stats(&mod_stat)?,
            }
        }
        let mut_item =
            player.get_mut_inventory().get_mut_item(item_id.clone())?;
        if let ItemType::Consumable(consum) = &mut mut_item.item_type {
            consum.amont -= 1;
            if consum.amont == 0 {
                let _ =
                    player.get_mut_inventory().remove_item(item_id.clone());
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
        let item = player.get_inventory().get_item(item_id.clone())?;
        if let ItemType::Equipement(equipement) = item.item_type.clone() {
            if equipement.equiped {
                let _ = player.equipement_remove(equipement.body_part.clone());
            } else {
                let _ = player.equipement_remove(equipement.body_part.clone());
                let _ = player.equipement_add(item_id.clone(), &equipement);
            }
        }
        let mut_item =
            player.get_mut_inventory().get_mut_item(item_id.clone())?;
        if let ItemType::Equipement(equipement) = &mut mut_item.item_type {
            equipement.equiped = !equipement.equiped
        }
        let new_hp = player.get_hp()?;
        if new_hp.clone() < 1 {
            let mut set_hp = HashMap::new();
            set_hp.insert("hp".to_string(), 1);
            player.set_stats(set_hp);
        }
        let response = item_id.clone();
        let player_state = player.get_state();
        let event = ServerEvent::UpdatePlayerState(player_state);
        let events = vec![event];
        Ok((CommandValue::UseValue(response), Some(events)))
    }
}

fn stat_changes(
    before: &HashMap<String, i32>,
    after: &HashMap<String, i32>,
) -> Vec<(String, i32)> {
    let mut changes: Vec<(String, i32)> = after
        .iter()
        .map(|(stat, value)| {
            (stat.clone(), value - before.get(stat).copied().unwrap_or(0))
        })
        .filter(|(_, diff)| *diff != 0)
        .collect();
    changes.sort_by_key(|(stat, _)| (stat != "hp", stat.clone()));
    changes
}
