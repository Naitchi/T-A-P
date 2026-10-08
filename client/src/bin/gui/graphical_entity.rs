use macroquad::texture::Texture2D;

pub struct GraphicEntity {
    pub name: String,
    pub asset_path: String,
    pub asset: Texture2D,
    pub asset_coord: (f32, f32),
    pub pos: (f32, f32),
    pub flip: bool,
    pub inventory: Vec<(String, u32, u32)>,
    pub is_chatting: bool,
    pub is_fighting: bool,
    pub print_inventory: bool,
    pub hp: i32,
    pub hp_max: i32,
    pub location: String,
}

impl GraphicEntity {
    pub fn rev_chatting(&mut self) {
        self.is_chatting = !self.is_chatting
    }

    pub fn rev_print_inventory(&mut self) {
        self.print_inventory = !self.print_inventory
    }
}
