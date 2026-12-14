use crate::game::struct_item::Item;
use crate::game::struct_item::{reverse_stats_mod, ItemType};
use crate::game::struct_player::Entity;
use crate::game::struct_world_data::WorldData;
use crate::protocol::struct_commands::Command;
use crate::utils::logger::{log, Level};
use serde_json::json;
use shared::entity_state::EntityState;
use shared::protocol::{
    CommandValue, EntityEquipement, ProtocolError, ServerEvent,
};
use uuid::Uuid;

use crate::game::struct_item::ItemEffect;
use shared::protocol::{FightLog, FightLogAction};
use std::collections::HashMap;

pub struct ItemUse {
    pub result: (CommandValue, Option<Vec<ServerEvent>>),
    pub action: FightLogAction,
    pub effect: Option<ItemEffect>,
}

impl WorldData {
    pub fn cmd_use(
        &mut self,
        command: &mut Command,
    ) -> Result<(CommandValue, Option<Vec<ServerEvent>>), ProtocolError> {
        if command.parameters.len() < 2 || command.parameters.len() > 3 {
            return Err(ProtocolError::InvalidArguments);
        }
        if self.fight_id_of(&command.username).is_ok() {
            return self.use_item_in_fight(command);
        }

        let used = self.use_item_logged(command)?;
        log(
            Level::Info,
            "item_used",
            json!({ "player": command.username, "item": command.parameters[1], "action": used.action }),
        );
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
        let item_id_str = &command.parameters[1];
        let item_id = Uuid::parse_str(item_id_str)
            .map_err(|_| ProtocolError::InvalidArguments)?;
        let target_id = &command.parameters[2];
        let item = self.get_item(&item_id)?;
        let item_name = item.name.clone();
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
                .get_item(&item_id)
                .is_ok_and(|item| matches!(&item.item_type, ItemType::Equipement(e) if e.equiped));
            if equiped {
                FightLogAction::Equip {
                    item: item_name,
                    changes,
                }
            } else {
                FightLogAction::Unequip {
                    item: item_name,
                    changes,
                }
            }
        } else {
            FightLogAction::UseItem {
                item: item_name,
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
        if command.parameters.len() < 2 || command.parameters.len() > 3 {
            return Err(ProtocolError::InvalidArguments);
        }
        let player = self.get_entity(&command.username)?;
        let item_id = Uuid::parse_str(command.parameters[1].as_ref())
            .map_err(|_| ProtocolError::InvalidArguments)?;
        if !player.get_inventory().items.contains(&item_id) {
            return Err(ProtocolError::ItemNotInInventory);
        }
        let result = match command.parameters[0].to_uppercase().as_str() {
            "CONSUM" => self.cmd_use_consumable(command),
            "EQUIP" => self.cmd_use_equipement(command),
            _ => return Err(ProtocolError::ItemNotUsable),
        };
        result
    }

    pub fn cmd_use_consumable(
        &mut self,
        command: &Command,
    ) -> Result<(CommandValue, Option<Vec<ServerEvent>>), ProtocolError> {
        let (player, target, item) = self.get_mut_cmd_use_consum(
            &command.username,
            &command.parameters[2],
            &command.parameters[1],
        )?;
        let mut events = Vec::new();
        let mut targ_id_name: Option<String> = None;
        if let ItemType::Consumable(consum) = &mut item.item_type {
            let mut mod_stat = consum.get_mod_stats();
            if !player.is_fighting() {
                if let Some(effect) = &consum.effect {
                    *mod_stat.entry(effect.stat.clone()).or_insert(0) +=
                        effect.amount * effect.turns as i32;
                }
            }
            if let Some(targ) = target {
                if targ.get_location_id() != player.get_location_id() {
                    return Err(ProtocolError::TargetNotFound);
                }
                let _ = targ.apply_mod_stats(&mod_stat);
                if targ.is_npc() {
                    targ_id_name = Some(String::from(targ.get_id()));
                } else {
                    targ_id_name = Some(targ.get_name());
                }
            } else {
                let _ = player.apply_mod_stats(&mod_stat);
            }
            consum.amont -= 1;
            if consum.amont < 1 {
                let _ = player.get_mut_inventory().remove_item(item.id);
            }
        }
        let player_state = self.get_entity_state(&command.username)?;
        let event_p = ServerEvent::UpdatePlayerState(player_state);
        events.push(event_p);
        let response = format!("CONSUM {}", command.parameters[1].clone());
        if let Some(id) = targ_id_name {
            let target_state: EntityState = self.get_entity_state(&id)?;
            let event_t = ServerEvent::UpdatePlayerState(target_state);
            events.push(event_t);
        }
        Ok((CommandValue::UseValue(response), Some(events)))
    }

    pub fn cmd_use_equipement(
        &mut self,
        command: &Command,
    ) -> Result<(CommandValue, Option<Vec<ServerEvent>>), ProtocolError> {
        if command.parameters[2] != command.username {
            return Err(ProtocolError::InvalidTarget);
        }
        let (player, item, old_item) = self.get_mut_cmd_use_equip(
            &command.username,
            &command.parameters[1],
        )?;

        if let ItemType::Equipement(equipement) = &mut item.item_type {
            let mod_stat = equipement.get_mod_stats();
            equipement.equiped = !equipement.equiped;
            if !equipement.equiped {
                let _ = player.equipement_remove(equipement.body_part.clone());
                let mod_stat = equipement.get_mod_stats();
                let reverse_mod = reverse_stats_mod(&mod_stat);
                player.apply_mod_stats(&reverse_mod)?;
            } else if let Some(old_i) = old_item {
                let _ = player.equipement_remove(equipement.body_part.clone());
                if let ItemType::Equipement(old_equip) = &mut old_i.item_type {
                    old_equip.equiped = !old_equip.equiped;
                    let reverse_old_mod =
                        reverse_stats_mod(&old_equip.get_mod_stats());
                    player.apply_mod_stats(&reverse_old_mod)?;
                }
                player.equipement_add(item.id, equipement)?;
                player.apply_mod_stats(&mod_stat)?;
            } else {
                if let ItemType::Equipement(equip) = item.item_type.clone() {
                    player.equipement_add(item.id, &equip)?;
                    player.apply_mod_stats(&mod_stat)?;
                }
            }
        } else {
            return Err(ProtocolError::internal(
                "Error this is not a equipement",
            ));
        }
        let entity_name = player.get_name();
        let equipement_state = player.get_equipement();
        let location_id = player.get_location_id();

        let players_in_room: Vec<String> = self
            .get_players_in(&location_id)
            .into_iter()
            .filter(|name| name != &command.username) // l'émetteur est déjà notifié
            .collect();

        let mut events = Vec::new();

        if !players_in_room.is_empty() {
            events.push(ServerEvent::UpdatePlayerEquipement(
                EntityEquipement {
                    entity_name,
                    equipement: equipement_state,
                    players_in_room,
                },
            ));
        }
        let player_state = self.get_entity_state(&command.username)?;
        let event = ServerEvent::UpdatePlayerState(player_state);
        events.push(event);
        let response = format!("EQUIP {}", command.parameters[1].clone());
        Ok((CommandValue::UseValue(response), Some(events)))
    }

    pub fn get_mut_cmd_use_consum(
        &mut self,
        player_name: &str,
        target_name: &str,
        item_id: &str,
    ) -> Result<(&mut Entity, Option<&mut Entity>, &mut Item), ProtocolError>
    {
        let item_id_uuid = Uuid::parse_str(item_id)
            .map_err(|_| ProtocolError::InvalidArguments)?;

        let WorldData {
            players_state,
            pnj_state,
            items_state,
            ..
        } = self;
        let mut target_uuid: Option<Uuid> = None;
        if !players_state.contains_key(target_name) {
            target_uuid = Some(
                Uuid::parse_str(target_name)
                    .map_err(|_| ProtocolError::InvalidArguments)?,
            );
        }

        let item = items_state
            .get_mut(&item_id_uuid)
            .ok_or(ProtocolError::ItemNotFound)?;
        if player_name == target_name {
            let player = players_state
                .get_mut(player_name)
                .ok_or(ProtocolError::PlayerNotFound)?;
            return Ok((player, None, item));
        }
        if let Some(npc_id) = target_uuid {
            let player = players_state
                .get_mut(player_name)
                .ok_or(ProtocolError::internal("Player not found"))?;

            let target = pnj_state
                .get_mut(&npc_id)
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

    pub fn get_mut_cmd_use_equip(
        &mut self,
        player_name: &str,
        item_id: &str,
    ) -> Result<(&mut Entity, &mut Item, Option<&mut Item>), ProtocolError>
    {
        let WorldData {
            players_state,
            items_state,
            ..
        } = self;

        let item_id_uuid = Uuid::parse_str(item_id)
            .map_err(|_| ProtocolError::InvalidArguments)?;
        let player = players_state
            .get(player_name)
            .ok_or(ProtocolError::PlayerNotFound)?;
        let item = items_state
            .get(&item_id_uuid)
            .ok_or(ProtocolError::ItemNotFound)?;
        let equipements = player.get_equipement();
        let mut old_item: Option<Uuid> = None;
        if let ItemType::Equipement(equip) = item.item_type.clone() {
            if !equip.equiped {
                let str_body_part = Self::body_part_to_str(equip.body_part);
                old_item = *equipements
                    .get(&str_body_part)
                    .ok_or(ProtocolError::internal("Body part unknown"))?;
            }
        } else {
            return Err(ProtocolError::InvalidArguments);
        }

        if let Some(old_item_id) = old_item {
            let [item, old_item] =
                items_state.get_disjoint_mut([&item_id_uuid, &old_item_id]);
            if let Some(i) = item {
                let mut_player = players_state
                    .get_mut(player_name)
                    .ok_or(ProtocolError::PlayerNotFound)?;
                Ok((mut_player, i, old_item))
            } else {
                Err(ProtocolError::ItemNotFound)
            }
        } else {
            let mut_player = players_state
                .get_mut(player_name)
                .ok_or(ProtocolError::PlayerNotFound)?;
            let mut_item = items_state
                .get_mut(&item_id_uuid)
                .ok_or(ProtocolError::ItemNotFound)?;
            Ok((mut_player, mut_item, None))
        }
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
