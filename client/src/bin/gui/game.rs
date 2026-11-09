use crate::assets::*;
use crate::drawing_utils::*;
use crate::graphical_entity::GraphicEntity;
use crate::interaction_menu::*;
use client::net::ServerListener;
use macroquad::prelude::*;
use shared::characters_enum::Characters;
use shared::const_def::*;
use shared::entity_state::EntityState;
use shared::protocol::*;
use shared::tiles_enum::Tile;
use std::net::TcpStream;
use std::sync::mpsc::Receiver;
use std::time::Instant;

pub struct Game {
    pub player: GraphicEntity,
    pub chats: Vec<(String, Instant)>,
    pub entities: Vec<GraphicEntity>,
    pub map_objects: Vec<Vec<Vec<Tile>>>,
    pub texture_tile: Texture2D,
    pub current_message: String,
    pub tile_width: f32,
    pub move_cooldown: f32,
    pub move_timer: f32,
    pub tile_height: f32,
    pub writer: TcpStream,
    pub event_box: Option<Receiver<String>>,
    pub npcs: Vec<String>, // DEBUG PURPOSE
    pub players: Vec<(String, (f32, f32))>,
    pub items: Vec<ItemView>,
    pub display_quests: bool,
    pub zoom: f32,
}

impl ServerListener for Game {
    fn event_box(&self) -> &Option<Receiver<String>> {
        &self.event_box
    }

    fn handle_server_line(&mut self, line: String) {
        if let Some(rest) = line.strip_prefix("try_move=") {
            if let Some((x, y)) = rest.split_once(',') {
                if let (Ok(x), Ok(y)) = (x.parse::<f32>(), y.parse::<f32>()) {
                    self.player.pos = (x, y);
                    return;
                }
            }
            return;
        }
        match ServerMessage::from_response(&line) {
            Some(ServerMessage::Event(ServerEvent::UpdateRoom(room))) => {
                self.interpret_room(room);
            }
            Some(ServerMessage::Event(ServerEvent::UpdateInventory(event))) => {
                self.interpret_inventory(event);
            }
            Some(ServerMessage::Event(ServerEvent::UpdateQuests(event))) => {
                self.interpret_quests(event);
            }
            Some(message) => {
                self.interpret_message(message);
            }
            None => println!("ERR PARSING: {:?}", line),
        }
    }
}

impl Game {
    pub async fn add_entity(&mut self, name: String) {
        if self.entities.iter().any(|entity| entity.name == name) {
            return;
        }

        let asset = match name.as_str() {
            "old_man" => Characters::PnjOldMan,
            "merchant" => Characters::PnjHoodCharacter,
            "priest" => Characters::PnjPriest,
            "skull" => Characters::PnjBlueSkull,
            "death" => Characters::PnjSquelettonSickle,
            "zombie" => Characters::PnjZombie,
            "cat" => Characters::PnjCat,
            "knight" => Characters::PnjKnightStick,
            "orc" => Characters::PnjOrc,
            "prisoner" => Characters::PnjPrisoner,
            "rock" => Characters::PnjRockHitter,
            "vampire" => Characters::PnjVampire,
            "nacked_man" => Characters::PnjNackedGuy,
            _ => Characters::PnjHoodCharacter,
        };

        // Dimensions de la carte
        let rows = self.map_objects.len();
        let cols = self.map_objects.first().map_or(0, |row| row.len());

        if rows == 0 || cols == 0 {
            return;
        }

        // Coordonnées aléatoires (colonnes, lignes)
        let x = macroquad::rand::gen_range(0, cols as i32) as f32;
        let y = macroquad::rand::gen_range(0, rows as i32) as f32;

        let player_state = EntityState {
            name,
            coord: (x, y),
            hp: 100,
            hp_max: 100,
            location: "start".to_string(),
            inventory: InventoryView {
                size: 1,
                items: vec![ItemView {
                    id: "underware".to_string(),
                    name: "underware".to_string(),
                    description: "underware".to_string(),
                    cost: 50,
                    details: serde_json::Value::Null,
                }],
            },
            is_fighting: false,
        };

        let pnj = Game::create_entity(
            player_state,
            vec![],
            "data/assets/pnj_assets.png",
            asset,
            false,
            100,
            100,
        )
        .await;

        self.entities.push(pnj);
    }

    pub async fn init(
        player_state: EntityState,
        asset_path: &str,
        asset_player: Characters,
        map_objects: Vec<Vec<Vec<Tile>>>,
        writer: TcpStream,
        event_box: Option<Receiver<String>>,
    ) -> Game {
        let player: GraphicEntity = Game::create_entity(
            player_state,
            vec![],
            asset_path,
            asset_player,
            true,
            100,
            100,
        )
        .await;
        let texture_tile: Texture2D = load_texture("data/assets/tiles_assets.png").await.unwrap();
        texture_tile.set_filter(FilterMode::Nearest);
        let current_message: String = "".to_string();
        let tile_width: f32 = texture_tile.width() / NB_OF_CELL;
        let tile_height: f32 = texture_tile.height() / NB_OF_CELL;
        Game {
            player,
            chats: vec![],
            entities: vec![],
            map_objects,
            texture_tile,
            current_message,
            tile_width,
            move_cooldown: 0.15,
            move_timer: 0.0,
            tile_height,
            writer,
            event_box,
            npcs: vec![],
            players: vec![],
            items: vec![],
            display_quests: false,
            zoom: ZOOM,
        }
    }

    pub async fn create_entity(
        player_state: EntityState,
        stuff: Vec<(Texture2D, (f32, f32))>,
        asset_path: &str,
        asset_player: Characters,
        playable: bool,
        hp: i32,
        hp_max: i32,
    ) -> GraphicEntity {
        let asset_coord: (f32, f32) = character_coord(&asset_player);
        let player_asset: Texture2D = load_texture(asset_path).await.unwrap();
        player_asset.set_filter(FilterMode::Nearest);
        let player: GraphicEntity = GraphicEntity::new(
            player_state.name,
            player_asset,
            stuff,
            asset_coord,
            player_state.coord,
            false,
            hp,
            hp_max,
            player_state.location,
            player_state.inventory,
            player_state.is_fighting,
        );
        player
    }

    pub fn update_map(&mut self, map_objects: Vec<Vec<Vec<Tile>>>) {
        self.map_objects = map_objects
    }

    pub fn update_entities(&mut self, entities: Vec<GraphicEntity>) {
        self.entities = entities;
    }

    pub async fn run_game(&mut self) -> (u8, (f32, f32)) {
        let base_width = 1280.0;
        let base_height = 720.0;
        loop {
            for name in self.npcs.clone() {
                self.add_entity(name).await;
            }
            self.handle_all_server_lines();

            clear_background(BLACK);
            draw_dungeon(
                &self.map_objects,
                &self.texture_tile,
                self.tile_width,
                self.tile_height,
                &mut self.entities,
                &mut self.player,
                self.zoom,
            );
            let scale_x = screen_width() / base_width;
            let scale_y = screen_height() / base_height;
            self.zoom = scale_x.min(scale_y) * 2.5;
            let (_, running) = self.key_player();
            draw_chat(&mut self.chats, self.current_message.clone());
            draw_hud(&mut self.player);
            self.draw_interaction_menu();
            match running {
                QUIT => return (QUIT, self.player.pos),
                LEAVE_COMBAT => println!("Player ran away from combat"),
                _ => {}
            }

            next_frame().await;
        }
    }
}
