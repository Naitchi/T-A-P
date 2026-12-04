use shared::protocol::ProtocolError;
use std::{fs::File, io::BufReader};
use crate::game::struct_world_config::WorldConfig;


pub fn load_world_config() -> Result<WorldConfig, ProtocolError> {
    let file = File::open("server/config/world.yaml")
        .map_err(|e| ProtocolError::internal(&format!("Error during world loading: {}", e)))?;
    let reader = BufReader::new(file);

    let config: WorldConfig = yaml_serde::from_reader(reader)
        .map_err(|e| ProtocolError::internal(&format!("Error during world loading: {}", e)))?;
    let _ = check_world_conf(&config)?;

    Ok(config)
}

// verifier la key start (location start) => check
// verifier les items et les mobs necessaire pour valider les quetes
// verifier les exists des salles, elles doivent etre a double sens => check
// verifier les tile bloquantes pour empecher le jouer de sortir de la map
// TODO requete 1024octets + verifier le \n et attendre 300ms (a voir) pour les command destructuré

// worlddata.get_players_in ne sert plus a rien => utiliser room.get_players_in() => check

pub fn get_oposit_dir(dir: &str) -> Result<String, ProtocolError> {
    let oposit = match dir {
        "east" => "west",
        "west" => "east",
        "north" => "south",
        "south" => "north",
        _ => return Err(ProtocolError::internal(&format!("Direction exit unknown {}", dir)))
    };
    Ok(oposit.to_string())
}

pub fn check_world_conf(wc: &WorldConfig) -> Result<(), ProtocolError> {

    let _ = wc.world.locations.get("start")
        .ok_or(ProtocolError::internal("Missing location 'start'"))?;

    for (key_loc, loc) in wc.world.locations.iter() {
        for (dir, key_loc_exit) in loc.exits.clone() {
            let oposit_dir = get_oposit_dir(dir.as_str())?;
            let exit_loc = wc.world.locations.get(&key_loc_exit)
            .ok_or(ProtocolError::internal(&format!("Exit location with key {} not found", key_loc_exit)))?;
            // let key_actual_loc = loc.exits.get(&oposit_dir)
            let key_actual_loc = exit_loc.exits.get(&oposit_dir)
            .ok_or(ProtocolError::internal(&format!("Error exits from {} and {} do not match", key_loc, key_loc_exit)))?;
            if key_actual_loc != key_loc {
                return Err(ProtocolError::internal(&format!("Error exits from {} and {} do not match", key_loc, key_loc_exit)))
            }
        }
    }
    Ok(())
}