<<<<<<< HEAD
use crate::game::struct_item::{ItemType, reverse_stats_mod};
use crate::game::struct_world_data::WorldData;
use crate::protocol::struct_commands::Command;
use shared::protocol::{CommandValue, ProtocolError, ServerEvent};
use crate::game::struct_player::Entity;
use crate::game::struct_item::Item;


// USE CONSUM consumable_id target_id
// USE EQUIP equipement_id

=======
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
>>>>>>> origin

impl WorldData {
    pub fn cmd_use(
        &mut self,
        command: &mut Command,
    ) -> Result<(CommandValue, Option<Vec<ServerEvent>>), ProtocolError> {
        if command.parameters.len() < 2 || command.parameters.len() > 3 {
            return Err(ProtocolError::InvalidArguments);
        }
<<<<<<< HEAD
        let result = match command.parameters[0].as_str() {
            "CONSUM" => self.cmd_use_consum(command),
            "EQUIP" => self.cmd_use_equip(command),
            _ => return Err(ProtocolError::InvalidArguments)
        };
        result
    }

    pub fn cmd_use_equip(
        &mut self,
        command: &mut Command
    ) -> Result<(CommandValue, Option<Vec<ServerEvent>>), ProtocolError> {
        let (player, item, old_item) = self.get_mut_cmd_use_equip(&command.username, &command.parameters[1])?;
        if let ItemType::Equipement(equipement) = &mut item.item_type {
            let mod_stat = equipement.get_mod_stats();
            equipement.equiped = !equipement.equiped;
            if let Some(old_i) = old_item {
                let _ = player.equipement_remove(equipement.body_part.clone());
                if let ItemType::Equipement(old_equip) = &mut old_i.item_type {
                    old_equip.equiped = !old_equip.equiped;
                    let reverse_old_mod = reverse_stats_mod(&old_equip.get_mod_stats());
                    player.apply_mod_stats(&reverse_old_mod);
                    player.apply_mod_stats(&mod_stat);
                }
            }
            else {
                if let ItemType::Equipement(equip) = item.item_type.clone() {
                    let _ = player.equipement_add(item.id.clone(), &equip);
                    player.apply_mod_stats(&mod_stat);
                }
=======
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
        let changed = if is_equipement { player_name } else { target_id };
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
        let mut_item = player.get_mut_inventory().get_mut_item(item_id.clone())?;
        if let ItemType::Consumable(consum) = &mut mut_item.item_type {
            consum.amont -= 1;
            if consum.amont == 0 {
                let _ = player.get_mut_inventory().remove_item(item_id.clone());
>>>>>>> origin
            }
        }
        else {
            return Err(ProtocolError::internal("Error this is not a equipement"));
        }
        let mut events = Vec::new();
<<<<<<< HEAD
=======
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
        let response = item_id.clone();
>>>>>>> origin
        let player_state = player.get_state();
        let event = ServerEvent::UpdatePlayerState(player_state);
        events.push(event);
        let response = format!("{}", item.id.clone());
        Ok((CommandValue::UseValue(response), Some(events)))
    }
<<<<<<< HEAD

    pub fn cmd_use_consum(
        &mut self,
        command: &mut Command
    ) -> Result<(CommandValue, Option<Vec<ServerEvent>>), ProtocolError> {
        let (player, target, item) = self.get_mut_cmd_use_consum(
            &command.username,
            &command.parameters[2],
            &command.parameters[1])?;
        let mut events = Vec::new();
        if let ItemType::Consumable(consum) = &mut item.item_type {
            let mod_stat = consum.get_mod_stats();
            if let Some(targ) = target {
                targ.apply_mod_stats(&mod_stat);
                let target_state = targ.get_state();
                let event_t = ServerEvent::UpdatePlayerState(target_state);
                events.push(event_t);
            }
            else {
                player.apply_mod_stats(&mod_stat);
            }
            consum.amont -= 1;
            if consum.amont < 1 {
                let _ = player.get_mut_inventory().remove_item(item.id.clone());
            }
        }
        let player_state = player.get_state();
        let event_p = ServerEvent::UpdatePlayerState(player_state);
        events.push(event_p);
        let response = format!("{}", item.id.clone());
        Ok((CommandValue::UseValue(response), Some(events)))
    }

    pub fn get_mut_cmd_use_equip(
        &mut self,
        player_name: &str,
        item_id: &str
    ) -> Result<(&mut Entity, &mut Item, Option<&mut Item>), ProtocolError> {
        let WorldData {
            players_state,
            items,
            ..
        } = self;

        let player = players_state.get(player_name)
        .ok_or(ProtocolError::PlayerNotFound)?;
        let item = items.get(item_id)
        .ok_or(ProtocolError::ItemNotFound)?;
        let equipements = player.get_equipement();
        let mut str_body_part = "".to_string();
        if let ItemType::Equipement(equip) = item.item_type.clone() {
            str_body_part = Self::body_part_to_str(equip.body_part);
        }
        let old_item = equipements.get(&str_body_part)
        .ok_or(ProtocolError::internal("Error body part unknown"))?;
        if let Some(old_item_id) = old_item {
            let [item, old_item] = items.get_disjoint_mut([item_id, old_item_id]);
            if let Some(i) = item {
                let mut_player = players_state.get_mut(player_name)
                .ok_or(ProtocolError::PlayerNotFound)?;
                return Ok((mut_player, i, old_item))
            }
            else {
                return Err(ProtocolError::ItemNotFound);
            }
        }
        else {
            let mut_player = players_state.get_mut(player_name)
            .ok_or(ProtocolError::PlayerNotFound)?;
            let mut_item = items.get_mut(item_id)
            .ok_or(ProtocolError::ItemNotFound)?;
            return Ok((mut_player, mut_item, None))
        }
    }

    pub fn get_mut_cmd_use_consum(
        &mut self,
        player_name: &str,
        target_name: &str,
        item_id: &str
    ) -> Result<(&mut Entity, Option<&mut Entity>, &mut Item), ProtocolError> {
        let WorldData {
            players_state,
            pnj_state,
            items,
            ..
        } = self;
        let item = items.get_mut(item_id)
        .ok_or(ProtocolError::ItemNotFound)?;
        if player_name == target_name {
            let player = players_state
                .get_mut(player_name)
                .ok_or(ProtocolError::PlayerNotFound)?;
            return Ok((player, None, item));
        }
        if pnj_state.contains_key(target_name) {
            let player = players_state
                .get_mut(player_name)
                .ok_or(ProtocolError::internal("Player not found"))?;

            let target = pnj_state
                .get_mut(target_name)
                .ok_or(ProtocolError::TargetNotFound)?;

            return Ok((player, Some(target), item));
        }

        let [Some(player), Some(target)] =
            players_state.get_disjoint_mut([player_name, target_name])
        else {
            return Err(ProtocolError::TargetNotFound);
        };

        Ok((player, Some(target), item))
    }
}
=======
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
>>>>>>> origin
