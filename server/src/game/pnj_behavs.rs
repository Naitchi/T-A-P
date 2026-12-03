use super::struct_player::Entity;

pub fn pnj_behaviour(entity: &mut Entity, player: &Entity) -> String {
    match entity.get_name().as_str() {
        // "Rodolph" => rodolph_behaviour(entity, player),
        // "The Keeper" => keeper_behaviour(entity, player),
        _ => entity.talk(player.get_name()),
    }
}

// TODO
// fn rodolph_behaviour(entity: &mut Entity, player: &Entity) -> String {
//     let inv = player.get_inventory();
//     for item in inv.items.clone() {
//         if item.name == "underware" {
//             return format!(
//                 "Oooooh {}, Nice slibard, i wish i had the same",
//                 player.get_name()
//             );
//         }
//     }
//     entity.talk(player.get_name())
// }

// fn keeper_behaviour(entity: &mut Entity, player: &Entity) -> String {
//     let kills = player.get_kills();
//     println!("kills: {:#?}", kills);
//     for enemy in kills {
//         if enemy == "Benoits" {
//             return format!("Wow You slained the orc, GG!");
//         }
//     }
//     entity.talk(player.get_name())
// }
