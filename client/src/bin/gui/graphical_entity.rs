use macroquad::texture::Texture2D;
use shared::entity_state::EntityState;

pub struct GraphicEntity {
    pub name: String,
    pub asset: Texture2D,
    pub asset_coord: (f32, f32),

    // from server
    pub pos: (f32, f32),
    pub flip: bool,
    pub hp: i32,
    pub hp_max: i32,
    pub location: String,
    pub inventory: Vec<(String, u32, u32)>,

    // for graph
    pub is_fighting: bool,
    pub is_chatting: bool,
    pub print_inventory: bool,
}

impl GraphicEntity {
    pub fn new(
        name: String,
        asset: Texture2D,
        asset_coord: (f32, f32),
        pos: (f32, f32),
        flip: bool,
        hp_max: i32,
        location: String,
        inventory: Vec<(String, u32, u32)>,
        is_fighting: bool,
    ) -> GraphicEntity {
        GraphicEntity {
            name,
            asset,
            asset_coord,
            pos,
            flip,
            hp: hp_max,
            hp_max,
            location,
            inventory,
            is_fighting: is_fighting,
            is_chatting: false,
            print_inventory: false,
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
        self.flip = entity.flip;
        self.hp = entity.hp;
        self.hp_max = entity.hp_max;
        self.location = entity.location.clone();
        self.inventory = entity.inventory.clone();
        self.is_fighting = entity.is_fighting;
    }
}
