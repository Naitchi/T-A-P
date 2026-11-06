// use crate::game::struct_player::Entity;
// use hashheap::*;
// // fn find_path() {
// //     let mut priority_map = HashHeap::<&str,u32>::new_minheap();
// // }

// fn get_next_coord(coord: (f32, f32), movement: &str) -> (f32, f32) {
//     let deplacement: (f32, f32) = match movement {
//         "N" => (0.0, -0.1),
//         "S" => (0.0, 0.1),
//         "E" => (0.1, 0.0),
//         "W" => (-0.1, 0.0),
//         _ => (0.0, 0.0),       
//     };
//     let result = (coord.0 + deplacement.0, coord.1 + deplacement.1);
//     result
// }

// fn get_neighbour(player: &mut Entity, map: &Vec<Vec<Vec<Tile>>>) -> Vec<((f32, f32))> {
//     let movements = vec!["N", "S", "E", "W"];
//     let mut neighbours: Vec<(f32, f32)> = Vec::new();
//     for m in movements {
//         if can_moove(player, map, m) {
//             let next_coord = get_next_coord(coord, m);
//             neighbours.push(next_coord);
//         }
//     }
//     neighbours
// }

// fn can_moove(player: &mut Entity, map: &Vec<Vec<Vec<Tile>>>, movement: &str) -> bool {
//     // checks if the player tries to moove in a blocked area
//     let deplacement: (f32, f32) = match movement {
//         "N" => (0.0, -0.1),
//         "S" => (0.0, 0.1),
//         "E" => (0.1, 0.0),
//         "W" => (-0.1, 0.0),
//         _ => (0.0, 0.0),
//     };
//     let (x, y) = player.get_coord();
//     let (x1, y1) = deplacement;
//     let new_col: usize = ((x + x1).round()) as usize;
//     let new_line: usize = ((y + y1).round()) as usize;
//     for tile in map[new_line][new_col].iter() {
//         if !is_blocking(tile) {
//             return false;
//         }
//         return true;
//     }
//     true
// }

