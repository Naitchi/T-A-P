use crate::assets::*;
use crate::drawing_utils::*;
use crate::graphical_entity::GraphicEntity;
use client::net::{init, send_command_to_serv};
use macroquad::prelude::*;
use shared::characters_enum::Characters;
use shared::const_def::*;
use shared::entity_state::EntityState;
use shared::tiles_enum::Tile;
use std::net::TcpStream;
use std::sync::mpsc::Receiver;
use std::time::Instant;

async fn add_entity(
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
        "Somewhere".to_string(),
        player_state.inventory,
        player_state.is_fighting,
    );
    player
}

pub struct Game {
    player: GraphicEntity,
    chats: Vec<(String, Instant)>,
    entities: Vec<GraphicEntity>,
    map_objects: Vec<Vec<Vec<Tile>>>,
    texture_tile: Texture2D,
    current_message: String,
    tile_width: f32,
    tile_height: f32,
    writer: TcpStream,
    event_box: Option<Receiver<String>>,
}

impl Game {
    pub async fn init(
        player_state: EntityState,
        asset_path: &str,
        asset_player: Characters,
        map_objects: Vec<Vec<Vec<Tile>>>,
        writer: TcpStream,
        event_box: Option<Receiver<String>>,
    ) -> Game {
        let player: GraphicEntity = add_entity(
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
            tile_height,
            writer,
            event_box,
        }
    }

    fn poll_server_messages(&mut self) -> String {
        if let Some(receiver) = &self.event_box {
            loop {
                match receiver.try_recv() {
                    Ok(line) => {
                        println!("Réponse du serveur : {line}");
                        return line;
                    }
                    Err(std::sync::mpsc::TryRecvError::Empty) => {
                        // Aucun nouveau message pour le moment.
                        break;
                    }
                    Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                        eprintln!("Connexion au serveur perdue.");
                        break;
                    }
                }
            }
        }
        return "".to_string();
    }

    fn send_command(&mut self, command: &str) {
        match send_command_to_serv(
            &mut Some(self.writer.try_clone().expect("Failed to clone stream")),
            command,
        ) {
            Ok(()) => println!("Commande envoyée : {command}"),
            Err(error) => eprintln!("Erreur d'envoi : {error}"),
        }
    }

    pub fn update_map(&mut self, map_objects: Vec<Vec<Vec<Tile>>>) {
        self.map_objects = map_objects
    }

    pub fn update_entities(&mut self, entities: Vec<GraphicEntity>) {
        self.entities = entities;
    }

    pub async fn run_game(&mut self) -> (u8, (f32, f32)) {
        self.send_command("LOOK");
        loop {
            let message = self.poll_server_messages();
            clear_background(BLACK);
            // if self.self.player.is_fighting {
            //     draw_fight_scene(&fight, tile_width, tile_height, self.entities, self.player);
            // } else {
            draw_dungeon(
                &self.map_objects,
                &self.texture_tile,
                self.tile_width,
                self.tile_height,
                &mut self.entities,
                &mut self.player,
            );
            // }
            let (message_in_loop, running) = self.key_player();
            self.chats.extend(message_in_loop);
            draw_chat(&mut self.chats, self.current_message.clone());
            draw_hud(&mut self.player);
            match running {
                QUIT => return (QUIT, self.player.pos),
                LEAVE_COMBAT => println!("Player ran away from combat"),
                _ => {}
            }
            next_frame().await;
        }
    }
    fn key_player(&mut self) -> (Vec<(String, Instant)>, u8) {
        let mut running: u8 = CONTINUE;
        if self.player.is_chatting {
            if is_key_pressed(KeyCode::Enter) {
                if !self.current_message.is_empty() {
                    if self.current_message.starts_with('>') {
                        self.current_message.remove(0);
                    }
                    if !self.current_message.is_empty() {
                        self.send_command(&format!("CHAT {}", self.current_message));
                        // let text: String = format!("{}: {}", self.player.get_name(), self.current_message);
                        // self.chats.push((text, Instant::now()));
                    }
                    self.current_message.clear();
                }
                self.player.rev_chatting();
            } else if is_key_pressed(KeyCode::Backspace) {
                if self.current_message.len() > 1 {
                    self.current_message.pop();
                }
            } else if is_key_pressed(KeyCode::Escape) {
                self.current_message.clear();
                self.player.rev_chatting();
            } else {
                if let Some(c) = get_char_pressed() {
                    if !c.is_control() {
                        self.current_message.push(c);
                    }
                }
            }
            return (self.chats.clone(), running);
        }
        if is_key_pressed(KeyCode::Enter) {
            self.player.rev_chatting();
            self.current_message.push_str(">");
            while get_char_pressed().is_some() {}
        }
        if is_key_pressed(KeyCode::W) {
            self.send_command("MOVE north");
        }
        if is_key_pressed(KeyCode::A) {
            self.send_command("MOVE west");
        }
        if is_key_pressed(KeyCode::S) {
            self.send_command("MOVE south");
        }
        if is_key_pressed(KeyCode::D) {
            self.send_command("MOVE east");
        }
        if is_key_pressed(KeyCode::I) {
            self.player.rev_print_inventory()
        }
        if is_key_pressed(KeyCode::O) {
            self.send_command("OPEN");
        }
        if is_key_pressed(KeyCode::T) {
            self.send_command("TALK old_man");
        }
        if is_key_pressed(KeyCode::K) {
            println!("Player {} tries to fight against someone", self.player.name);
        }
        if is_key_pressed(KeyCode::G) {
            self.send_command("TAKE");
        }
        if is_key_pressed(KeyCode::Escape) {
            if self.player.is_fighting {
                println!("player {} leaves the fight", self.player.name)
                // self.player.rev_combat();
                // running = LEAVE_COMBAT;
                // let x: String = format!("{} leaved the fight", self.player.get_name());
                // self.chats.push((x, Instant::now()))
            } else {
                running = QUIT;
            }
        }
        if self.player.print_inventory {
            self.chats.extend(draw_inventory(&mut self.player));
        }
        (self.chats.clone(), running)
    }
}
