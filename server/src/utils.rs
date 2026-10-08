fn can_moove(player: &mut Entity, map: &Vec<Vec<Vec<Tile>>>, movement: &str) -> bool {
    let deplacement: (f32, f32) = match movement {
        "N" => (0.0, -0.1),
        "S" => (0.0, 0.1),
        "E" => (0.1, 0.0),
        "W" => (-0.1, 0.0),
        _ => (0.0, 0.0),
    };
    let (x, y) = player.get_pos();
    let (x1, y1) = deplacement;
    let new_col: usize = ((x + x1).round()) as usize;
    let new_line: usize = ((y + y1).round()) as usize;
    for tile in map[new_line][new_col].iter() {
        let (_, _, info, _) = tile.coord();
        if info == 0.0 {
            return false;
        }
    }
    return true;
}

fn activate_around(player: &mut Entity, map_objects: &mut Vec<Vec<Vec<Tile>>>) {
    let (px, py) = player.get_pos();
    let x: isize = px.round() as isize;
    let y: isize = py.round() as isize;
    for dy in -1..=1 {
        for dx in -1..=1 {
            if dx == 0 && dy == 0 {
                continue;
            }
            let nx: isize = x + dx;
            let ny: isize = y + dy;
            if nx < 0 || ny < 0 {
                continue;
            }
            let nx: usize = nx as usize;
            let ny: usize = ny as usize;
            if ny >= map_objects.len() || nx >= map_objects[ny].len() {
                continue;
            }
            for (_index, tile) in map_objects[ny][nx].iter_mut().enumerate() {
                let new_tile: Tile = Tile::activate_tile(&tile);
                if new_tile != Tile::Void {
                    *tile = new_tile
                }
            }
        }
    }
}

fn grab_object(
    player: &mut Entity,
    map_objects: &mut Vec<Vec<Vec<Tile>>>,
) -> Vec<(String, Instant)> {
    let (px, py) = player.get_pos();
    let x: usize = px.round() as usize;
    let y: usize = py.round() as usize;
    let mut destroy: Vec<(usize, usize, usize)> = vec![];
    let mut chat: Vec<(String, Instant)> = vec![];

    for (index, tile) in map_objects[y][x].iter().enumerate() {
        let item: String = tile.get_object();
        if !item.is_empty() {
            let text: String = format!("{} grabbed the item {}", player.get_name(), item);
            chat.push((text, Instant::now()));
            player.add_inventory(10, item.to_string());
            destroy.push((y, x, index));
            break;
        }
    }
    for (y, x, index) in destroy.into_iter().rev() {
        map_objects[y][x].remove(index);
    }
    chat
}

fn interact_with_others(
    player: &mut Entity,
    entities: &mut [(Entity, (Texture2D, (f32, f32)))],
    interaction: u8,
    fight: &mut Fight,
) -> Vec<(String, Instant)> {
    let (x, y) = player.get_pos();
    let mut chats: Vec<(String, Instant)> = vec![];
    for (entity, _) in entities.iter_mut() {
        let (ex, ey) = entity.get_pos();
        let dx: f32 = x - ex;
        let dy: f32 = y - ey;
        let dist: f32 = (dx * dx + dy * dy).sqrt();
        if dist <= 2.0 {
            if interaction == TALK {
                let text: String = pnj_behaviour(entity, player);
                chats.push((text, Instant::now()));
            } else if interaction == ATTACK && !player.is_fighting() {
                player.rev_combat();
                fight.add_in_team(player.get_name(), 1);
                fight.add_in_team(entity.get_name(), 2);
                let text: String = format!(
                    "{}: starts a fight against {}",
                    player.get_name(),
                    entity.get_name()
                );
                chats.push((text, Instant::now()));
            } else if interaction == ATTACK && player.is_fighting() {
                fight.add_in_team(entity.get_name(), 2);
                let text: String = format!(
                    "{} Joined the fight agains {}",
                    entity.get_name(),
                    player.get_name()
                );
                chats.push((text, Instant::now()));
            }
        }
    }
    return chats;
}
