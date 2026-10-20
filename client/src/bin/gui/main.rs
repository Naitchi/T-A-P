mod assets;
mod connect_interface;
mod drawing_utils;
mod game;
mod graphical_entity;

use crate::assets::*;
use crate::connect_interface::*;
use crate::game::Game;
use crate::graphical_entity::GraphicEntity;
use client::net::{init, send_command_to_serv, ServerListener};
use macroquad::prelude::*;
use shared::characters_enum::*;
use shared::const_def::*;
use shared::entity_state::*;
use shared::tiles_enum::*;
use std::time::Instant;

fn window_conf() -> Conf {
    Conf {
        window_title: "T-A-P".to_string(),
        fullscreen: false,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let Some((player_name, writer, event_box)) = connect().await else {
        return;
    };
    let player_state = EntityState {
        name: player_name,
        coord: (0.0, 0.0),
        hp: 100,
        hp_max: 100,
        location: "start".to_string(),
        inventory: vec![],
        is_fighting: false,
    };
    let asset_player = Characters::CharGreenKnightFight;
    let asset_path: &str = "data/assets/player_assets.png";
    let map_objects: Vec<Vec<Vec<Tile>>> = vec![
        vec![vec![Tile::Floor2], vec![Tile::Floor2], vec![Tile::Floor2]],
        vec![vec![Tile::Floor2], vec![Tile::Floor2], vec![Tile::Floor2]],
    ];
    let mut game = Game::init(
        player_state,
        asset_path,
        asset_player,
        map_objects,
        writer,
        event_box,
    )
    .await;
    loop {
        game.run_game().await;
        next_frame().await;
    }
}
