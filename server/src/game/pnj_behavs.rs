// use super::struct_player::Entity;

// pub fn pnj_behaviour(entity: &mut Entity, player: &Entity) -> String {
//     match entity.get_name().as_str() {
//         "Vald" => vamp_behaviour(entity, player),
//         _ => entity.talk(player.get_name()),
//     }
// }

// // TODO
// fn vamp_behaviour(entity: &mut Entity, player: &Entity, ale_id: String, potion_id: String) -> String {
//     let inv = player.get_inventory();
//     for item_id in inv.items.clone() {
//         if item_id == ale_id {
//             return format!("NOOOO {} GET THIS ALE AWAY FROM ME", player.get_name());
//         }
//         if item_id == potion_id {
//             return format!("PLEASE {} GIVE THIS POTION TO ME", player.get_name());
//         }
//     }
//     entity.talk(player.get_name())
// }
