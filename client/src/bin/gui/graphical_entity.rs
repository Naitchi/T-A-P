use std::collections::HashMap;

use crate::assets::{character_coord, stuff_coord, switch_character};
use crate::drawing_utils::draw_asset;
use macroquad::color::Color;
use macroquad::texture::Texture2D;
use shared::characters_enum::Characters;
use shared::protocol::BodyPartView::Weapon;
use shared::protocol::ProtocolError::ItemInUse;
use shared::protocol::{ItemTypeView, QuestsView};
use shared::{entity_state::EntityState, protocol::InventoryView};

#[derive(Debug)]
pub struct GraphicEntity {
    pub name: String,
    pub id: String,
    asset: Texture2D,
    stuff: Vec<(String, (Texture2D, (f32, f32)))>,
    character: Characters,

    // from server
    pub pos: (f32, f32),
    pub flip: bool,
    pub stats: HashMap<String, i32>,
    pub location: String,
    pub inventory: InventoryView,
    pub active_quests: QuestsView,
    pub fight_pos: (f32, f32),

    // for graph
    pub is_fighting: bool,
    pub is_chatting: bool,
    pub print_inventory: bool,
    pub rot: f32,
}

impl GraphicEntity {
    pub fn new(
        name: String,
        id: String,
        asset: Texture2D,
        stuff: Vec<(String, (Texture2D, (f32, f32)))>,
        character: Characters,
        pos: (f32, f32),
        flip: bool,
        stats: HashMap<String, i32>,
        location: String,
        inventory: InventoryView,
        is_fighting: bool,
    ) -> GraphicEntity {
        GraphicEntity {
            name: name.clone(),
            id: id.clone(),
            asset,
            stuff,
            character,
            pos,
            flip,
            stats,
            location,
            inventory,
            is_fighting,
            is_chatting: false,
            print_inventory: false,
            active_quests: QuestsView {
                player_name: name.clone(),
                quests: vec![],
            },
            fight_pos: (0.0, 0.0),
            rot: 0.0,
        }
    }

    pub fn rev_chatting(&mut self) {
        self.is_chatting = !self.is_chatting
    }

    pub fn rev_print_inventory(&mut self) {
        self.print_inventory = !self.print_inventory
    }

    pub fn update_pos(&mut self, new_pos: (f32, f32)) {
        self.pos = new_pos
    }

    pub fn update_from_server(&mut self, entity: &EntityState) {
        // takes an entityState from server and update the garphical visu
        self.name = entity.name.clone();
        self.pos = entity.coord;
        self.stats = entity.stats.clone();
        self.location = entity.location.clone();
        self.inventory = entity.inventory.clone();
        self.is_fighting = entity.is_fighting;
        self.flip = entity.flip;
    }

    fn add_stuff(&mut self, new_stuff: (Texture2D, (f32, f32)), item_name: String) {
        let (stuff_texture, new_asset_coord) = new_stuff;
        self.stuff
            .push((item_name, (stuff_texture, new_asset_coord)))
    }

    fn remove_from_stuff(&mut self, item_id: &str) {
        if let Some(index) = self.stuff.iter().position(|(id, _)| id == item_id) {
            self.stuff.remove(index);
        }
    }

    pub fn handle_equipement(&mut self, item_id: &str, stuff_texture: Texture2D) {
        let mut opt_stuff = None;
        let item_id_string = String::from(item_id);
        for item in self.inventory.items.iter() {
            if item_id_string.as_str() == item_id {
                match item.item_type.clone() {
                    ItemTypeView::Equipement(equipement) => {
                        opt_stuff = Some((
                            item_id_string.clone(),
                            equipement.equiped,
                            stuff_texture.clone(),
                            stuff_coord(&item.name),
                            equipement.body_part,
                        ))
                    }
                    _ => {}
                }
            }
        }
        if let Some((item_id, equiped, texture, coord, body_part)) = opt_stuff {
            if equiped {
                self.remove_from_stuff(&item_id);
                match body_part {
                    Weapon(_) => self.character = switch_character(self.character.clone()),
                    _ => {}
                }
            } else {
                self.add_stuff((texture, coord), item_id);
                match body_part {
                    Weapon(_) => self.character = switch_character(self.character.clone()),
                    _ => {}
                }
            }
        }
    }

    pub fn draw_entity(&self, tw: f32, th: f32, pos_map: (f32, f32), zoom: f32, color: Color) {
        let mut assets_to_print: Vec<(Texture2D, (f32, f32))> =
            vec![(self.asset.clone(), character_coord(&self.character))];
        for (_, datas) in self.stuff.iter() {
            assets_to_print.push(datas.clone());
        }
        for (asset, pos_asset) in assets_to_print.iter() {
            draw_asset(
                tw,
                th,
                asset,
                pos_map,
                *pos_asset,
                (self.flip, false),
                self.rot,
                zoom,
                color,
            );
        }
    }
}
