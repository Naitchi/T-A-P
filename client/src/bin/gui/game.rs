use crate::assets::*;
use crate::drawing_utils::*;
use crate::graphical_entity::GraphicEntity;
use client::net::ServerListener;
use macroquad::prelude::*;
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
    pub pnj_texture: Texture2D,
    pub player_texture: Texture2D,
}

impl ServerListener for Game {
    fn event_box(&self) -> &Option<Receiver<String>> {
        &self.event_box
    }

    fn handle_server_line(&mut self, line: String) {
        if line.starts_with("OK Quest") {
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
            Some(message) => {
                self.interpret_message(message);
            }
            None => println!("ERR PARSING: {:?}", line),
        }
    }
}

impl Game {
    pub async fn add_entity(&mut self, entity: &EntityState) {
        if self
            .entities
            .iter()
            .any(|some_entity| some_entity.name == entity.name)
        {
            return;
        }

        // let player_state = EntityState {
        //     name: entity.name.clone(),
        //     id: entity.id.clone(),
        //     coord: entity.coord,
        //     hp: entity.hp,
        //     hp_max: entity.hp_max,
        //     location: entity.location.clone(),
        //     inventory: InventoryView {
        //         size: 0,
        //         items: vec![],
        //     },
        //     is_fighting: false,
        //     character: entity.character.clone(),
        // };

        let pnj = Game::create_entity(entity, vec![], self.pnj_texture.clone());

        self.entities.push(pnj);
    }

    pub async fn init(
        player_state: EntityState,
        map_objects: Vec<Vec<Vec<Tile>>>,
        writer: TcpStream,
        event_box: Option<Receiver<String>>,
    ) -> Game {
        let texture_tile: Texture2D = load_texture("data/assets/tiles_assets.png").await.unwrap();
        texture_tile.set_filter(FilterMode::Nearest);
        let pnj_texture = load_texture("data/assets/pnj_assets.png").await.unwrap();
        pnj_texture.set_filter(FilterMode::Nearest);
        let player_texture = load_texture("data/assets/player_assets.png").await.unwrap();
        player_texture.set_filter(FilterMode::Nearest);
        let player: GraphicEntity =
            Game::create_entity(&player_state, vec![], player_texture.clone());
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
            pnj_texture,
            player_texture,
        }
    }

    pub fn create_entity(
        player_state: &EntityState,
        stuff: Vec<(Texture2D, (f32, f32))>,
        texture: Texture2D,
    ) -> GraphicEntity {
        let player: GraphicEntity = GraphicEntity::new(
            player_state.name.clone(),
            player_state.id.clone(),
            texture,
            stuff,
            character_coord(&player_state.character),
            player_state.coord,
            false,
            player_state.hp,
            player_state.hp_max,
            player_state.location.clone(),
            player_state.inventory.clone(),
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

    fn update_zoom(&mut self) {
        let side_w: f32 = 200.0;
        let chat_h: f32 = 180.0;
        let cols = self.map_objects.first().map_or(1, |r| r.len()) as f32;
        let rows = self.map_objects.len().max(1) as f32;
        self.zoom = ((screen_width() - side_w) / (cols * self.tile_width))
            .min((screen_height() - chat_h) / (rows * self.tile_height))
            .max(1.0);
    }

    fn add_new_entities(&mut self) {
        let player_name = &self.player.name;
        let candidates = self
            .npcs
            .iter()
            .chain(self.players.iter().filter(|p| &p.name != player_name));

        for state in candidates {
            if self.entities.iter().any(|e| e.name == state.name) {
                continue;
            }
            let entity = Game::create_entity(state, vec![], self.pnj_texture.clone());
            self.entities.push(entity);
        }
    }

    fn display_game(&mut self) -> u8 {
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
            let running_dungeon = self.key_player_dungeon();
            if running_dungeon == QUIT {
                return running_dungeon;
            }
            self.draw_interaction_menu_dungon();
            let map_width = self.map_objects.first().map_or(0.0, |row| row.len() as f32)
                * self.tile_width
                * self.zoom;
            let map_height = self.map_objects.len() as f32 * self.tile_height * self.zoom;

            draw_hud(
                &self.player,
                self.players_connected,
                self.players_in_room,
                self.zoom,
                map_width,
                map_height,
            );
            draw_chat(&mut self.chats, self.current_message.clone(), self.zoom);
        }
        CONTINUE
    }

    pub async fn run_game(&mut self) -> (u8, (f32, f32)) {
        let base_width = 1280.0;
        let base_height = 720.0;
        self.send_command("INFO_DISPLAY");
        loop {
            self.update_zoom();
            // let map_width = cols * self.tile_width * self.zoom;
            // let map_height = rows * self.tile_height * self.zoom;
            let mut running = CONTINUE;
            clear_background(BLACK);

            if self.handle_all_server_lines().is_err() {
                running = QUIT;
            }

            self.add_new_entities();

            let running_display = self.display_game();
            if running_display == QUIT {
                running = QUIT;
            }

            if running == QUIT {
                return (QUIT, self.player.pos);
            }
            next_frame().await;
        }
    }
}
