use crate::assets::*;
use crate::drawing_utils::*;
use crate::graphical_entity::GraphicEntity;
use client::net::ServerListener;
use macroquad::prelude::*;
use shared::characters_enum::Characters;
use shared::const_def::*;
use shared::entity_state::EntityState;
use shared::protocol::*;
use shared::struct_fight::Fight;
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
    pub move_timer: f32,
    pub tile_height: f32,
    pub writer: TcpStream,
    pub event_box: Option<Receiver<String>>,
    pub npcs: Vec<EntityState>, // DEBUG PURPOSE
    pub players: Vec<EntityState>,
    pub items: Vec<ItemView>,
    pub display_quests: bool,
    pub zoom: f32,
    pub fight_scene: Option<Fight>,
    pub inventory_scroll: f32,
    pub target: Option<String>,
    pub players_connected: u32,
    pub players_in_room: u32,
}

impl ServerListener for Game {
    fn event_box(&self) -> &Option<Receiver<String>> {
        &self.event_box
    }

    fn handle_server_line(&mut self, line: String) {
        if let Some(rest) = line.strip_prefix("OK Quest") {
            return;
        }
        if let Some(rest) = line.strip_prefix("OK players=") {
            if let Ok(n) = rest.parse::<u32>() {
                self.players_connected = n;
            }
            return;
        }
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
            Some(ServerMessage::Event(ServerEvent::UpdateFight(fight))) => {
                self.interpret_fight(fight);
            }
            Some(ServerMessage::Event(ServerEvent::RoomLeave(player))) => {
                println!("player: {:#?}", player);
                self.interpret_leave(player);
            }
            Some(ServerMessage::Event(ServerEvent::UpdateRoom(room))) => {
                self.interpret_room(room);
            }
            Some(ServerMessage::Event(ServerEvent::UpdateInventory(event))) => {
                self.interpret_inventory(event);
            }
            Some(ServerMessage::Event(ServerEvent::UpdateQuests(event))) => {
                self.interpret_quests(event);
            }
            Some(ServerMessage::Event(ServerEvent::InitFight(event))) => {
                println!("ICI INIT FIGHT {:#?} FIN", event)
            }
            Some(ServerMessage::Event(ServerEvent::JoinFight(event))) => {
                println!("ICI JOIN FIGHT {:#?} FIN", event)
            }
            Some(ServerMessage::Event(ServerEvent::UpdateFight(event))) => {
                println!("ICI UPDATE FIGHT {:#?} FIN", event);
            }
            Some(message) => {
                self.interpret_message(message);
            }
            None => println!("ERR PARSING: {:?}", line),
        }
    }
}

impl Game {
    pub async fn add_entity(&mut self, entity: EntityState) {
        if self
            .entities
            .iter()
            .any(|some_entity| some_entity.name == entity.name)
        {
            return;
        }

        let player_state = EntityState {
            name: entity.name,
            id: entity.id,
            coord: entity.coord.clone(),
            hp: entity.hp,
            hp_max: entity.hp_max,
            location: entity.location.clone(),
            inventory: InventoryView {
                size: 0,
                items: vec![],
            },
            is_fighting: false,
            character: entity.character.clone(),
        };

        let pnj =
            Game::create_entity(player_state, vec![], "data/assets/pnj_assets.png", 100, 100).await;

        self.entities.push(pnj);
    }

    pub async fn init(
        player_state: EntityState,
        asset_path: &str,
        map_objects: Vec<Vec<Vec<Tile>>>,
        writer: TcpStream,
        event_box: Option<Receiver<String>>,
    ) -> Game {
        let player: GraphicEntity =
            Game::create_entity(player_state, vec![], asset_path, 100, 100).await;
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
            move_timer: 0.0,
            tile_height,
            writer,
            event_box,
            npcs: vec![],
            players: vec![],
            items: vec![],
            display_quests: false,
            zoom: ZOOM,
            fight_scene: None,
            inventory_scroll: 0.0,
            target: None,
            players_connected: 0,
            players_in_room: 0,
        }
    }

    pub async fn create_entity(
        player_state: EntityState,
        stuff: Vec<(Texture2D, (f32, f32))>,
        asset_path: &str,
        hp: i32,
        hp_max: i32,
    ) -> GraphicEntity {
        let asset_coord: (f32, f32) = character_coord(&player_state.character);
        let player_asset: Texture2D = load_texture(asset_path).await.unwrap();
        player_asset.set_filter(FilterMode::Nearest);
        let player: GraphicEntity = GraphicEntity::new(
            player_state.name,
            player_state.id.clone(),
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
        self.send_command("INFO_DISPLAY");
        loop {
            let mut running = CONTINUE;
            clear_background(BLACK);

            for entity in self.npcs.clone() {
                self.add_entity(entity).await;
            }
            for player in self.players.clone() {
                if player.name == self.player.name {
                    continue;
                }
                self.add_entity(player).await;
            }
            self.handle_all_server_lines();
            if self.player.is_fighting {
                if let Some(fight) = &self.fight_scene {
                    draw_fight_scene(
                        fight,
                        self.tile_width,
                        self.tile_height,
                        &mut self.entities,
                        &mut self.player,
                        self.zoom,
                    );
                    self.draw_interaction_menu_fight();
                }
            } else {
                draw_dungeon(
                    &self.map_objects,
                    &self.texture_tile,
                    self.tile_width,
                    self.tile_height,
                    &mut self.entities,
                    &mut self.player,
                    self.zoom,
                );
                let (_, running_dungeon) = self.key_player_dungeon();
                running = running_dungeon;
                self.draw_interaction_menu_dungon();
                draw_hud(
                    &mut self.player,
                    self.players_connected,
                    self.players_in_room,
                );
                draw_chat(&mut self.chats, self.current_message.clone(), self.zoom);
            }
            let scale_x = screen_width() / base_width;
            let scale_y = screen_height() / base_height;
            self.zoom = scale_x.min(scale_y) * 2.5;
            match running {
                QUIT => return (QUIT, self.player.pos),
                _ => {}
            }

            next_frame().await;
        }
    }
}
