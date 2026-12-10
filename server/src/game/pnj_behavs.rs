use super::struct_player::Entity;

pub fn pnj_behaviour(entity: &mut Entity, player: &Entity) -> String {
    match entity.get_name().as_str() {
        "Rodolph" => rodolph_behaviour(entity, player),
        "The Keeper" => keeper_behaviour(entity, player),
        _ => entity.talk(player.get_name()),
    }
}

fn rodolph_behaviour(entity: &mut Entity, player: &Entity) -> String {
    entity.talk(player.get_name())
}

fn keeper_behaviour(entity: &mut Entity, player: &Entity) -> String {
    entity.talk(player.get_name())
}
