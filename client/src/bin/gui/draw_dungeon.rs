use crate::{
    assets::{items_coord, rotate_tile, tile_coord},
    color_def::{SHADOW, TEXT_COLOR, TORCH_LIGNTING},
    drawing_utils::{draw_asset, DrawParams},
    game::Game,
    graphical_entity::GraphicEntity,
};
use macroquad::prelude::*;
use shared::{const_def::FONT_SIZE, tiles_enum::Tile};

// (row, col, x, y, rotation, (flipx, flipy), asset, color)
type TileToDraw<'a> = (
    usize,
    usize,
    f32,
    f32,
    f32,
    (bool, bool),
    &'a Texture2D,
    Color,
);

impl Game {
    pub fn draw_dungeon(&self) {
        let tw = self.s_world.tile_width;
        let th = self.s_world.tile_height;
        let mut not_printed: Vec<TileToDraw> = vec![];
        let mut always_last: Vec<TileToDraw> = vec![];
        let mut all_entities: Vec<&GraphicEntity> = Vec::new();
        for entity in self.s_entities.entities.iter() {
            all_entities.push(entity);
        }
        all_entities.sort_by(|a, b| a.pos.1.total_cmp(&b.pos.1));
        let Some(player) = self.s_entities.player() else {
            return;
        };
        let (pl_x, pl_y) = player.pos;
        for (row, line) in self.s_world.map_objects.iter().enumerate() {
            for (col, cell) in line.iter().enumerate() {
                for tile in cell {
                    if *tile == Tile::Empty {
                        continue;
                    }

                    let color: Color = if player.location != "basement" {
                        WHITE
                    } else if self.dist((pl_x, pl_y), (col as f32, row as f32)) <= 1.5 {
                        ORANGE
                    } else {
                        SHADOW
                    };
                    let (rotation, flipx, flipy) = rotate_tile(tile);
                    let (x, y, order) = tile_coord(tile);
                    match order {
                        0.0 => {
                            draw_asset(
                                DrawParams {
                                    tile_size: (tw, th),
                                    pos_map: (row as f32, col as f32),
                                    pos_asset: (x, y),
                                    flip: (flipx, flipy),
                                    rotation,
                                    zoom: self.zoom,
                                },
                                &self.s_world.texture_tile,
                                color,
                            );
                        }
                        1.0 => {
                            not_printed.push((
                                row,
                                col,
                                x,
                                y,
                                rotation,
                                (flipx, flipy),
                                &self.s_world.texture_tile,
                                color,
                            ));
                        }

                        2.0 => {
                            always_last.push((
                                row,
                                col,
                                x,
                                y,
                                rotation,
                                (flipx, flipy),
                                &self.s_world.texture_tile,
                                color,
                            ));
                        }
                        _ => {}
                    }
                }
            }
        }
        for item in self.s_world.items.iter() {
            let (x, y) = item.pos;
            let (asset_x, asset_y, order) = items_coord(&item.name);

            let color: Color = if player.location != "basement" {
                WHITE
            } else if self.dist((pl_x, pl_y), (x, y)) <= 1.5 {
                TORCH_LIGNTING
            } else {
                SHADOW
            };
            match order {
                0.0 => {
                    draw_asset(
                        DrawParams {
                            tile_size: (tw, th),
                            pos_map: (y, x),
                            pos_asset: (asset_x, asset_y),
                            zoom: self.zoom,
                            ..Default::default()
                        },
                        &self.s_world.texture_items,
                        color,
                    );
                }
                1.0 => {
                    not_printed.push((
                        y as usize,
                        x as usize,
                        asset_x,
                        asset_y,
                        0.0,
                        (false, false),
                        &self.s_world.texture_items,
                        color,
                    ));
                }

                _ => {
                    always_last.push((
                        y as usize,
                        x as usize,
                        asset_x,
                        asset_y,
                        0.0,
                        (false, false),
                        &self.s_world.texture_items,
                        color,
                    ));
                }
            }
        }

        for row in 0..self.s_world.map_objects.len() {
            for joueur in all_entities.iter() {
                let (px, py) = joueur.pos;
                if (py + 0.5).round() as usize == row {
                    let text = joueur.name.clone();
                    let text_width =
                        measure_text(&text, None, (FONT_SIZE * self.zoom) as u16, 1.0).width;
                    let text_x = px * tw * self.zoom + (tw * self.zoom - text_width) / 2.0;
                    let text_y = py * th * self.zoom - 5.0;
                    let color: Color;
                    let mut draw_name = true;
                    if player.location != "basement" {
                        color = WHITE;
                    } else if joueur.id == player.id || self.dist(joueur.pos, player.pos) <= 1.5 {
                        color = TORCH_LIGNTING;
                    } else {
                        color = SHADOW;
                        draw_name = false;
                    }
                    if draw_name {
                        draw_text(&text, text_x, text_y, FONT_SIZE * self.zoom, TEXT_COLOR);
                    }
                    joueur.draw_entity(
                        tw,
                        th,
                        (py, px),
                        self.zoom,
                        color,
                        &self.s_entities.stuff_texture,
                    );
                }
            }
            for (tile_row, col, x, y, rotation, flip, asset, color) in not_printed.iter() {
                if *tile_row == row {
                    draw_asset(
                        DrawParams {
                            tile_size: (tw, th),
                            pos_map: (*tile_row as f32, *col as f32),
                            pos_asset: (*x, *y),
                            flip: *flip,
                            rotation: *rotation,
                            zoom: self.zoom,
                        },
                        asset,
                        *color,
                    );
                }
            }
        }
        for (row, col, x, y, rotation, flip, asset, color) in always_last.iter() {
            draw_asset(
                DrawParams {
                    tile_size: (tw, th),
                    pos_map: (*row as f32, *col as f32),
                    pos_asset: (*x, *y),
                    flip: *flip,
                    rotation: *rotation,
                    zoom: self.zoom,
                },
                asset,
                *color,
            );
        }
    }
}
