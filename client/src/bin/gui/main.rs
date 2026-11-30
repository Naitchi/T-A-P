mod assets;
mod color_def;
mod command_server;
mod connect_interface;
mod draw_dungeon;
mod drawing_utils;
mod fight_gui;
mod game;
mod graphical_entity;
mod impl_inventory;
mod input_player;
mod interaction_menu;

use crate::connect_interface::*;
use crate::game::Game;
use macroquad::prelude::*;
use shared::characters_enum::*;
use shared::entity_state::*;
use shared::protocol::*;
use shared::tiles_enum::*;
use std::collections::HashMap;
use std::net::TcpStream;
use std::sync::mpsc::Receiver;
use uuid::Uuid;

struct App {
    writer: TcpStream,
    event_box: Option<Receiver<String>>,
    player_name: String,
    player_char: Characters,
}

impl App {
    async fn init() -> Option<App> {
        let (player_name, player_char, writer, event_box) = connect().await?;

        Some(App {
            writer,
            event_box: Some(event_box),
            player_name,
            player_char,
        })
    }
    async fn run(self) {
        let asset_player: Characters = self.player_char;
        let player_state = EntityState {
            name: self.player_name.clone(),
            // id: self.player_name.clone(),
            id: uuid::Uuid::new_v4(),
            coord: (0.0, 0.0),
            stats: HashMap::new(),
            location: "start".to_string(),
            inventory: InventoryView {
                size: 1,
                items: vec![],
            },
            is_fighting: false,
            character: asset_player.clone(),
            flip: false,
        };
        let map_objects: Vec<Vec<Vec<Tile>>> = vec![
            vec![vec![Tile::Floor2], vec![Tile::Floor2], vec![Tile::Floor2]],
            vec![vec![Tile::Floor2], vec![Tile::Floor2], vec![Tile::Floor2]],
        ];
        let mut game: Game =
            Game::init(player_state, map_objects, self.writer, self.event_box).await;
        // Game::init(self.player_name, map_objects, self.writer, self.event_box).await;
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
