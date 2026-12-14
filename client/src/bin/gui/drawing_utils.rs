use crate::color_def::{
    BUTTON_COLOR, BUTTON_HOVER, RECT_BACKGROUND, TEXT_COLOR, TEXT_DIM,
};
use crate::game::EntitiesGui;
use crate::graphical_entity::GraphicEntity;
use macroquad::prelude::*;
use shared::const_def::*;
use shared::protocol::QuestsView;
use shared::struct_fight::Fight;
use std::time::Instant;

/// Where and how `draw_asset` draws one tile of a texture.
#[derive(Clone, Copy)]
pub struct DrawParams {
    /// Width and height of one tile, in pixels.
    pub tile_size: (f32, f32),
    /// Cell on the screen, as (row, col).
    pub pos_map: (f32, f32),
    /// Cell in the texture, as (x, y).
    pub pos_asset: (f32, f32),
    /// (flip_x, flip_y).
    pub flip: (bool, bool),
    pub rotation: f32,
    pub zoom: f32,
}

impl Default for DrawParams {
    fn default() -> Self {
        DrawParams {
            tile_size: (0.0, 0.0),
            pos_map: (0.0, 0.0),
            pos_asset: (0.0, 0.0),
            flip: (false, false),
            rotation: 0.0,
            zoom: 1.0,
        }
    }
}

pub fn draw_asset(
    params: DrawParams,
    asset: &Texture2D,
    lightning_info: Color,
) {
    let DrawParams {
        tile_size: (tw, th),
        pos_map: (row, col),
        pos_asset: (x, y),
        flip: (flipx, flipy),
        rotation,
        zoom,
    } = params;

    let draw_x = (col * tw * zoom).floor();
    let draw_y = (row * th * zoom).floor();

    let next_x = ((col + 1.0) * tw * zoom).ceil();
    let next_y = ((row + 1.0) * th * zoom).ceil();

    draw_texture_ex(
        asset,
        draw_x,
        draw_y,
        lightning_info,
        DrawTextureParams {
            source: Some(Rect::new(x * tw, y * th, tw, th)),
            flip_x: flipx,
            flip_y: flipy,
            rotation,
            dest_size: Some(Vec2::new(
                next_x - draw_x + 1.0,
                next_y - draw_y + 1.0,
            )),
            ..Default::default()
        },
    );
}

pub fn draw_button(
    display_data: (f32, f32, f32, f32, f32),
    text: &str,
    hovered_color: Color,
    button_color: Color,
    text_color: Color,
    draw_interaction_button: bool,
) -> bool {
    if !(draw_interaction_button) {
        return false;
    }
    let (x, y, width, height, zoom) = display_data;
    let (mouse_x, mouse_y) = mouse_position();
    let hovered = mouse_x >= x
        && mouse_x <= x + width
        && mouse_y >= y
        && mouse_y <= y + height;
    let color = if hovered { hovered_color } else { button_color };
    draw_rectangle(x, y, width, height, color);
    let font_size = (FONT_SIZE * zoom) as u16;
    let dimensions = measure_text(text, None, font_size, 1.0);
    draw_text(
        text,
        x + (width - dimensions.width) / 2.0,
        y + (height + dimensions.height) / 2.0,
        font_size as f32,
        text_color,
    );
    hovered && is_mouse_button_pressed(MouseButton::Left)
}

pub fn draw_quests(quests: QuestsView, zoom: f32) {
    let max_height = screen_height();
    let max_width = screen_width();
    let panel_x = 5.0;
    let panel_y = 5.0;
    let panel_width = max_width / 2.0;
    let panel_height = max_height - 10.0;
    draw_rectangle(
        panel_x,
        panel_y,
        panel_width,
        panel_height,
        RECT_BACKGROUND,
    );
    let text_color = TEXT_COLOR;
    let margin = 5.0 * zoom;
    let line_height = 5.0 * zoom;
    let mut y = panel_y + margin + line_height;
    draw_text(
        "Quetes",
        panel_x + margin,
        y,
        (FONT_SIZE + 10.0) * zoom,
        text_color,
    );
    y += line_height + 5.0 * zoom;
    for (index, quest) in quests.quests.iter().enumerate() {
        if y + line_height > panel_y + panel_height {
            break;
        }
        draw_text(
            format!("{}. {}", index + 1, quest.name),
            panel_x + margin,
            y,
            (FONT_SIZE + 5.0) * zoom,
            text_color,
        );
        y += line_height;
        draw_text(
            format!("From : {}", quest.giver),
            panel_x + margin + 10.0 * zoom,
            y,
            FONT_SIZE * zoom,
            TEXT_DIM,
        );
        y += line_height;
        draw_text(
            format!("Description : {}", quest.description),
            panel_x + margin + 10.0 * zoom,
            y,
            FONT_SIZE * zoom,
            TEXT_DIM,
        );
        y += line_height + 3.0 * zoom;
    }
}

pub fn draw_chat(
    sentences: &mut Vec<(String, Instant)>,
    current_message: String,
    zoom: f32,
) {
    let max_height: f32 = screen_height();
    if sentences.len() > 5 {
        sentences.remove(0);
    }
    let font_size = (10.0 * zoom) as u16;
    let line_height = 10.0 * zoom;
    if let Some((_last_msg, sendend)) = sentences.last() {
        if sendend.elapsed().as_secs() < 5 || !current_message.is_empty() {
            for (i, (text, _time)) in sentences.iter().rev().enumerate() {
                let y =
                    max_height - 10.0 * zoom - (i + 1) as f32 * line_height;
                draw_text(text, 20.0 * zoom, y, font_size as f32, TEXT_COLOR);
            }
        }
    }
    draw_text(
        &current_message,
        20.0 * zoom,
        max_height - 10.0 * zoom,
        font_size as f32,
        TEXT_DIM,
    );
}

fn wrap_text(text: &str, max_width: f32, font_size: u16) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    let mut current = String::new();
    for word in text.split_whitespace() {
        let candidate = if current.is_empty() {
            word.to_string()
        } else {
            format!("{} {}", current, word)
        };

        if measure_text(&candidate, None, font_size, 1.0).width <= max_width {
            current = candidate;
            continue;
        }
        if !current.is_empty() {
            lines.push(std::mem::take(&mut current));
        }
        let mut chunk = String::new();
        for c in word.chars() {
            chunk.push(c);
            if measure_text(&chunk, None, font_size, 1.0).width > max_width
                && chunk.len() > 1
            {
                let last = chunk.pop().unwrap();
                lines.push(std::mem::take(&mut chunk));
                chunk.push(last);
            }
        }
        current = chunk;
    }
    if !current.is_empty() {
        lines.push(current);
    }
    lines
}

pub fn draw_logs(logs: &[String], zoom: f32, map_width: f32, bottom_y: f32) {
    let margin = 5.0 * zoom;
    let padding = 3.0 * zoom;
    let font_size = (7.0 * zoom).round() as u16;
    let line_height = font_size as f32 * 1.3;

    let panel_x = map_width + margin;
    let panel_y = margin;
    let panel_w = screen_width() - panel_x - margin;
    let panel_h = bottom_y - margin - panel_y;
    if panel_w <= 0.0 || panel_h <= 0.0 {
        return;
    }

    draw_rectangle(panel_x, panel_y, panel_w, panel_h, RECT_BACKGROUND);
    draw_rectangle_lines(
        panel_x,
        panel_y,
        panel_w,
        panel_h,
        1.0 * zoom,
        WHITE,
    );

    let text_x = panel_x + padding;
    let available_width = panel_w - padding * 2.0;
    let bottom = panel_y + panel_h - padding;
    let top = panel_y + padding;

    let mut line_index = 0;
    for text in logs.iter().rev() {
        let mut lines: Vec<String> = Vec::new();
        for segment in text.split('\n') {
            if measure_text(segment, None, font_size, 1.0).width
                > available_width
            {
                lines.extend(wrap_text(segment, available_width, font_size));
            } else {
                lines.push(segment.to_string());
            }
        }
        for line in lines.iter().rev() {
            let baseline = bottom
                - line_index as f32 * line_height
                - font_size as f32 * 0.2;
            if (baseline - font_size as f32) < top {
                return;
            }
            draw_text(line, text_x, baseline, font_size as f32, TEXT_COLOR);
            line_index += 1;
        }
    }
}

pub fn draw_hud(
    player: &GraphicEntity,
    players_connected: u32,
    players_in_room: u32,
    zoom: f32,
    map_width: f32,
    map_height: f32,
) -> f32 {
    let mut hp_string = None;
    if let Some(hp) = player.stats.get("hp") {
        if let Some(hp_max) = player.stats.get("hp_max") {
            hp_string = Some(format!("hp: {}/{}", hp, hp_max))
        }
    }
    let mut lines: Vec<String> = vec![
        format!("players connected: {}", players_connected),
        format!("players in room: {}", players_in_room),
        format!("player: {}", player.name),
        format!("room: {}", player.location),
    ];
    if let Some(string_hp) = hp_string {
        lines.push(string_hp);
    }
    let font_size = 7.0 * zoom;
    let line_height = font_size * 1.3;
    let margin = 5.0 * zoom;
    let padding = 3.0 * zoom;
    let text_width = lines
        .iter()
        .map(|line| measure_text(line, None, font_size as u16, 1.0).width)
        .fold(0.0_f32, f32::max);
    let panel_width = text_width + padding * 2.0;
    let panel_height = lines.len() as f32 * line_height + padding * 2.0;
    let panel_x = map_width + margin;
    let panel_y = (map_height - margin - panel_height)
        .min(screen_height() - margin - panel_height)
        .max(0.0);

    draw_rectangle(panel_x, panel_y, panel_width, panel_height, BUTTON_COLOR);
    draw_rectangle_lines(
        panel_x,
        panel_y,
        panel_width,
        panel_height,
        1.0 * zoom,
        WHITE,
    );

    for (i, line) in lines.iter().enumerate() {
        let baseline = panel_y + padding + (i as f32 + 1.0) * line_height
            - (line_height - font_size);
        draw_text(line, panel_x + padding, baseline, font_size, TEXT_COLOR);
    }

    panel_y
}

fn draw_health_bar(
    x: f32,
    y: f32,
    width: f32,
    height: f32,
    hp: i32,
    max_hp: i32,
    zoom: f32,
) {
    let ratio = hp as f32 / max_hp as f32;
    draw_rectangle(x, y, width * zoom, height * zoom, DARKGRAY);
    let color = if ratio > 0.6 {
        GREEN
    } else if ratio > 0.3 {
        ORANGE
    } else {
        RED
    };
    draw_rectangle(x, y, width * zoom * ratio, height * zoom, color);
    draw_rectangle_lines(x, y, width * zoom, height * zoom, 1.0 * zoom, WHITE);
}

pub fn draw_fight_scene(
    fight: &Fight,
    tw: f32,
    th: f32,
    entities_struct: &mut EntitiesGui,
    zoom: f32,
) {
    let stuff_texture = entities_struct.stuff_texture.clone();
    let title = "COMBAT";
    let title_size = measure_text(title, None, (30.0 * zoom) as u16, 1.0);
    draw_text(
        title,
        (12.0 * tw * zoom - title_size.width) / 2.0,
        2.0 * th * zoom,
        30.0 * zoom,
        TEXT_COLOR,
    );
    for (team, x, flip) in
        [(&fight.blue, 2.0, false), (&fight.red, 10.0, true)]
    {
        for (i, fighter) in team.iter().enumerate() {
            let y = 5.0 + i as f32 * 2.0;
            let hp = fighter.stats.get("hp").copied().unwrap_or(0);
            let hp_max =
                fighter.stats.get("hp_max").copied().unwrap_or(1).max(1);
            if let Some(entity) = entities_struct
                .entities
                .iter_mut()
                .find(|entity| entity.id == String::from(fighter.id))
            {
                draw_health_bar(
                    x * PIX_PER_CELL * zoom,
                    (y * PIX_PER_CELL - 10.0) * zoom,
                    tw,
                    2.0 * zoom,
                    hp,
                    hp_max,
                    zoom,
                );
                entity.draw_entity(
                    tw,
                    th,
                    (y, x),
                    zoom,
                    WHITE,
                    &stuff_texture,
                );
                entity.fight_pos = (x, y);
                entity.flip = flip;
            }
        }
    }
}

pub fn draw_command_buttons(
    x: f32,
    y: f32,
    zoom: f32,
    target_opt: Option<&str>,
    text: &str,
    command: &str,
    keycode: KeyCode,
) -> Option<String> {
    let mut command = command.to_string();
    if let Some(target) = target_opt {
        command = format!("{} {}", command, target);
    }
    let text_size = measure_text(text, None, (10.0 * zoom) as u16, 1.0);
    if draw_button(
        (x, y, text_size.width, text_size.height, zoom),
        text,
        BUTTON_HOVER,
        BUTTON_COLOR,
        TEXT_COLOR,
        true,
    ) || is_key_pressed(keycode)
    {
        return Some(command);
    }
    None
}
