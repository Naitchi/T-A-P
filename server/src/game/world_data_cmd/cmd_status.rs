use super::super::struct_world_data::WorldData;
use crate::protocol::struct_commands::Command;
use shared::protocol::{CommandValue, ServerEvent, StatusResult};

impl WorldData {
    // TODO pour l'instant c'est une version basique pour moi il faudrai rajouter les stats ou un truc comme ca on verra
    // Et pourquoi pas faire le jeu en hardcore en mode tu tombe tu respawn plus mais je crois que le sujet nous empeche de faire ca. apres ca pourrait etre un mode en plus.

    pub fn cmd_status(&mut self, command: &mut Command) -> Result<(CommandValue, Option<Vec<ServerEvent>>), String> {
        if !command.parameters.is_empty() {
            return Err("Error parameter for cmd STATUS: expected 0 argument".to_string());
        }
        let player = self
            .players_state
            .get(&command.username)
            .ok_or("Err username unknown")?;
        let status = if player.is_fighting() {
            "combat"
        } else {
            "healthy"
        };
        Ok((CommandValue::StatusValue(StatusResult {
            hp: player.get_hp(),
            max_hp: player.get_hp_max(),
            status: status.to_string(),
        }), None))
    }
}
