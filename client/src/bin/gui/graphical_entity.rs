use crate::drawing_utils::draw_asset;
use macroquad::texture::Texture2D;
use shared::protocol::QuestsView;
use shared::{entity_state::EntityState, protocol::InventoryView};
pub struct GraphicEntity {
    pub name: String,
    pub id: String,
    pub asset: Texture2D,
    pub stuff: Vec<(Texture2D, (f32, f32))>,
    pub asset_coord: (f32, f32),

    // from server
    pub pos: (f32, f32),
    pub flip: bool,
    pub hp: i32,
    pub hp_max: i32,
    pub location: String,
    pub inventory: InventoryView,
    pub active_quests: QuestsView,
    pub fight_pos: (f32, f32),

    // for graph
    pub is_fighting: bool,
    pub is_chatting: bool,
    pub print_inventory: bool,
}

impl GraphicEntity {
    pub fn new(
        name: String,
        id: String,
        asset: Texture2D,
        stuff: Vec<(Texture2D, (f32, f32))>,
        asset_coord: (f32, f32),
        pos: (f32, f32),
        flip: bool,
        hp: i32,
        hp_max: i32,
        location: String,
        inventory: InventoryView,
        is_fighting: bool,
    ) -> GraphicEntity {
        GraphicEntity {
            name: name.clone(),
            id: id.clone(),
            asset,
            stuff,
            asset_coord,
            pos,
            flip,
            hp,
            hp_max,
            location,
            inventory,
            is_fighting: is_fighting,
            is_chatting: false,
            print_inventory: false,
            active_quests: QuestsView {
                player_name: name.clone(),
                quests: vec![],
            },
            fight_pos: (0.0, 0.0),
        }
    }
    pub fn rev_chatting(&mut self) {
        self.is_chatting = !self.is_chatting
    }

    pub fn rev_print_inventory(&mut self) {
        self.print_inventory = !self.print_inventory
    }

    pub fn update_from_server(&mut self, entity: &EntityState) {
        // takes an entityState from server and update the garphical visu
        self.name = entity.name.clone();
        self.pos = entity.coord;
        self.hp = entity.hp;
        self.hp_max = entity.hp_max;
        self.location = entity.location.clone();
        self.inventory = entity.inventory.clone();
        self.is_fighting = entity.is_fighting;
    }

    pub fn change_asset(&mut self, new_asset: Texture2D) {
        self.asset = new_asset
    }

    pub fn add_stuff(&mut self, new_stuff_asset: Texture2D, new_asset_coord: (f32, f32)) {
        self.stuff.push((new_stuff_asset, new_asset_coord))
    }

    pub fn draw_entity(&self, tw: f32, th: f32, pos_map: (f32, f32), zoom: f32) {
        let mut assets_to_print: Vec<(Texture2D, (f32, f32))> =
            vec![(self.asset.clone(), self.asset_coord)];
        assets_to_print.extend(self.stuff.clone());
        for (asset, pos_asset) in assets_to_print.iter() {
            draw_asset(
                tw,
                th,
                asset,
                pos_map,
                *pos_asset,
                (self.flip, false),
                0.0,
                zoom,
            );
        }
    }
}
