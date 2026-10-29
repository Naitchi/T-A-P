mod assets;
mod command_server;
mod connect_interface;
mod drawing_utils;
mod game;
mod graphical_entity;
mod input_player;

use crate::assets::*;
use crate::connect_interface::*;
use crate::game::Game;
use crate::graphical_entity::GraphicEntity;
use chrono::Local;
use client::net::{init, send_command_to_serv, ServerListener};
use macroquad::prelude::*;
use shared::characters_enum::*;
use shared::const_def::*;
use shared::entity_state::*;
use shared::protocol::InventoryView;
use shared::protocol::ItemView;
use shared::tiles_enum::*;
use std::net::TcpStream;
use std::sync::mpsc::Receiver;
use std::time::Instant;

pub fn timestamp() -> String {
    Local::now().format("%H:%M:%S").to_string()
}

struct App {
    writer: TcpStream,
    event_box: Option<Receiver<String>>,
    player_name: String,
    logs: Vec<String>,
    chats: Vec<(String, Instant)>,
}

impl ServerListener for App {
    fn event_box(&self) -> &Option<Receiver<String>> {
        &self.event_box
    }

    fn handle_server_line(&mut self, line: String) {
        println!("Réponse du serveur : {line}");
        self.chats.push((line, Instant::now()));
    }
}

impl App {
    pub async fn init() -> Option<App> {
        let (player_name, writer, event_box) = connect().await?;

        Some(App {
            writer,
            event_box: Some(event_box),
            player_name,
            logs: Vec::new(),
            chats: Vec::new(),
        })
    }
    pub fn log(&mut self, message: &str) {
        self.logs.push(format!("[{}] {}", timestamp(), message));
    }
    pub async fn run(self) {
        let player_state = EntityState {
            name: self.player_name.clone(),
            coord: (0.0, 0.0),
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
        let asset_player: Characters = Characters::CharRedKnightFight;
        let asset_path: &str = "data/assets/player_assets.png";
        let map_objects: Vec<Vec<Vec<Tile>>> = vec![
            vec![vec![Tile::Floor2], vec![Tile::Floor2], vec![Tile::Floor2]],
            vec![vec![Tile::Floor2], vec![Tile::Floor2], vec![Tile::Floor2]],
        ];
        let mut game: Game = Game::init(
            player_state,
            asset_path,
            asset_player,
            map_objects,
            self.writer,
            self.event_box,
        )
        .await;
        game.run_game().await;
    }
}

fn window_conf() -> Conf {
    Conf {
        window_title: "T-A-P".to_string(),

        // Dimensions de la fenêtre
        window_width: 1280,
        window_height: 720,

        // Affichage
        fullscreen: false,
        window_resizable: true,
        high_dpi: true,

        // Anticrénelage MSAA
        sample_count: 4,

        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    if let Some(app) = App::init().await {
        app.run().await;
    } else {
        eprintln!("Not able to connect to server.");
    }
}
