use std::collections::HashMap;

use crate::assets::{character_coord, get_char_hand, stuff_coord};
use crate::drawing_utils::{draw_asset, DrawParams};
use macroquad::color::Color;
use macroquad::texture::Texture2D;
use shared::characters_enum::Characters;
use shared::protocol::QuestsView;
use shared::{entity_state::EntityState, protocol::InventoryView};
use uuid::Uuid;

#[derive(Debug)]
pub struct GraphicEntity {
    pub name: String,
    pub id: String,
    asset: Texture2D,
    pub equipement: HashMap<String, Option<Uuid>>,
    pub character: Characters,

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
    pub fn new(player_state: &EntityState, asset: Texture2D) -> GraphicEntity {
        GraphicEntity {
            name: player_state.name.clone(),
            id: String::from(player_state.id),
            asset,
            equipement: player_state.equipement.clone(),
            character: player_state.character.clone(),
            pos: player_state.coord,
            flip: player_state.flip,
            stats: player_state.stats.clone(),
            location: player_state.location.clone(),
            inventory: player_state.inventory.clone(),
            is_fighting: player_state.is_fighting,
            is_chatting: false,
            print_inventory: false,
            active_quests: QuestsView {
                player_name: player_state.name.clone(),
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
        self.name = entity.name.clone();
        self.pos = entity.coord;
        self.stats = entity.stats.clone();
        self.location = entity.location.clone();
        self.inventory = entity.inventory.clone();
        self.equipement = entity.equipement.clone();
        self.is_fighting = entity.is_fighting;
        self.flip = entity.flip;
    }

    pub fn get_stuff_coord_from_id(&self, opt_id: &Option<Uuid>) -> Option<(f32, f32)> {
        let Some(id) = opt_id else {
            return None;
        };
        for x in self.inventory.items.iter() {
            if x.id == *id {
                return Some(stuff_coord(&x.name));
            }
        }
        None
    }

    pub fn draw_entity(
        &self,
        tw: f32,
        th: f32,
        pos_map: (f32, f32),
        zoom: f32,
        color: Color,
        stuff_texture: &Texture2D,
    ) {
        let mut character = self.character.clone();
        let mut assets_to_print: Vec<(&Texture2D, (f32, f32))> = vec![];
        for (body_part, opt_id) in self.equipement.iter() {
            if opt_id.is_some() && body_part == "Weapon" {
                character = get_char_hand(self.character.clone());
            }
        }
        assets_to_print.push((&self.asset, character_coord(&character)));
        for id in self.equipement.values() {
            if let Some(item_coord) = self.get_stuff_coord_from_id(id) {
                assets_to_print.push((stuff_texture, item_coord));
            }
        }
        for (asset, pos_asset) in assets_to_print.iter() {
            draw_asset(
                DrawParams {
                    tile_size: (tw, th),
                    pos_map,
                    pos_asset: *pos_asset,
                    flip: (self.flip, false),
                    rotation: self.rot,
                    zoom,
                },
                asset,
                color,
            );
        }
    }
}
