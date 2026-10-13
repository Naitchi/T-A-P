mod assets;
mod drawing_utils;
mod graphical_entity;
mod gui;

use crate::assets::*;
use crate::graphical_entity::GraphicEntity;
use crate::gui::run_gui;

use macroquad::prelude::*;
use shared::characters_enum::*;
use shared::const_def::*;
use std::time::Instant;

async fn add_entity(
    name: String,
    coord: (f32, f32),
    asset_path: &str,
    asset_player: Characters,
    entities: &mut Vec<GraphicEntity>,
    playable: bool,
    hp: i32,
) {
    let asset_coord: (f32, f32) = character_coord(asset_player);
    let player_asset: Texture2D = load_texture(asset_path).await.unwrap();
    player_asset.set_filter(FilterMode::Nearest);
    let player: GraphicEntity = GraphicEntity::new(
        name,
        player_asset,
        asset_coord,
        coord,
        false,
        hp,
        "Somewhere".to_string(),
    );
    entities.push(player)
}

fn window_conf() -> Conf {
    Conf {
        window_title: "T-A-P".to_string(),
        fullscreen: true,
        ..Default::default()
    }
}
#[macroquad::main(window_conf)]
async fn main() {}
