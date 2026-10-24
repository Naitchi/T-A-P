use std::fmt::format;

use super::struct_player::Entity;

pub fn pnj_behaviour(entity: &mut Entity, player: &Entity) -> String {
    match entity.get_name().as_str() {
        "michel" => vamp_behaviour(entity, player),
        _ => entity.talk(player.get_name()),
    }
}

// TODO
fn vamp_behaviour(entity: &mut Entity, player: &Entity) -> String {
    // for (name, _quantity, _cost) in player.get_inventory() {
    //     if name == "ale" {
    //         return format!("NOOOO {} GET THIS ALE AWAY FROM ME", player.get_name());
    //     }
    //     if name == "Potion" {
    //         return format!("PLEASE {} GIVE THIS POTION TO ME", player.get_name());
    //     }
    let inv = player.get_inventory();
    for item in inv.items {
        if item.name == "ale" {
            return format!("NOOOO {} GET THIS ALE AWAY FROM ME", player.get_name());
        }
        if item.name == "Potion" {
            return format!("PLEASE {} GIVE THIS POTION TO ME", player.get_name());
        }
    }
    entity.talk(player.get_name())
}
