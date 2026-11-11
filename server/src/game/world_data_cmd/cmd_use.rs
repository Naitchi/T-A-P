use std::f32::consts::E;

use shared::protocol::{CommandValue, ProtocolError, ServerEvent};
use shared::tiles_enum::Tile::SeAngle;
use crate::game::struct_item::{BodyPart, ConsumableItem, EquipementItem, Item, ItemType};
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
        let player = self.get_entity(&command.username)?;
        let item_id = command.parameters[0];
        let target_id = command.parameters[1];
        let item = self
        .items
        .get(&item_id)
        .ok_or(ProtocolError::ItemNotFound)?;
        if !player.get_inventory().check_in(item_id) {
            return Err(ProtocolError::ItemNotInInventory)
        }
        let result = match item {
            ItemType::Equipement => {
                let part = match item.body_part {
                    BodyPart::Weapon => "Weapon",
                    BodyPart::Head => "Head",
                    BodyPart::Chest => "Chest",
                    BodyPart::Legs => "Legs",
                    BodyPart::Arms => "Arms",
                };
                self.cmd_use_equipement(item, part, &mut player)
            }
            ItemType::Consumable => {

            }
        }
    }

    pub fn cmd_use_consumable(
        &mut self,
        item: &ConsumableItem,
        player: &mut Entity,
        target: &mut Entity
    ) -> Result<(CommandValue, Option<Vec<ServerEvent>>), ProtocolError> {

    }

    pub fn cmd_use_equipement(
        &mut self,
        item: &EquipementItem,
        part: &str,
        player: &mut Entity,
    ) -> Result<(CommandValue, Option<Vec<ServerEvent>>), ProtocolError> {

        let old = player.equipement_remove(part);
        if let Some(equipement) = old {
            let old_item = Item::Equipement(equipement);
            let old_mod = &equipement.stat_mod;
            
            player.add_inventory(old_item);
        }
        player.equipement_add(item, part);
        let response = format!("OK USE {}\n", item.id);
        Ok((CommandValue::UseValue(response), None))
    }
}