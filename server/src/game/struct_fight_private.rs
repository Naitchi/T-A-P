use shared::struct_fight::{Status, Team};
use uuid::Uuid;

use crate::game::{struct_player::Entity, struct_world_data::WorldData};

// TODO implementer ca dans le monde dans un hash map qui contient tout les fight non-terminer
pub struct FightPrivate {
    id: Uuid,
    turn_nb: u32,
    turn_order: Vec<String>,
    player_turn: usize,
    status: Status,
    red: Vec<String>,
    blue: Vec<String>,
    ready: Vec<String>,
}

pub struct FightInfo {
    pub turn_nb: u32,
    pub player_turn: Option<String>,
    pub status: Status,
    pub red: Vec<String>,
    pub blue: Vec<String>,
}

/*
    TODO il me faut une commande pour commencer une attaque: ATTACK
     il me faut une commande pour join un combat d'un joueur en mode ATTACK JOIN <name>
     il me faut une commande pour ready up => READY => UNREADY
     si 50% des joueurs sont pret -> timer -> changement du status
     si 100% des joueurs sont pret -> changement de status
     il me faut une commande pour quand le joueur fait une action
     il me faut un event pour prevenir les autres joueurs.
     ou un event pour le joueur pour lui dire qu'il peut pas faire ca.
*/

impl FightPrivate {
    pub fn new_fight() -> FightPrivate {
        FightPrivate {
            id: Uuid::new_v4(),
            turn_nb: 1,
            status: Status::WAITING4START,
            red: Vec::new(),
            blue: Vec::new(),
            turn_order: Vec::new(),
            ready: Vec::new(),
            player_turn: 0,
        }
    }

    pub fn get_info_for_client(&self) -> FightInfo {
        return FightInfo {
            status: self.status.clone(),
            turn_nb: self.turn_nb,
            player_turn: self.current_player().cloned(),
            red: self.red.clone(),
            blue: self.blue.clone(),
        };
    }

    pub fn add_in_team(&mut self, player_name: &String, team: Team) -> Result<(), String> {
        if self.team_of(&player_name).is_none() && self.status == Status::WAITING4START {
            match team {
                Team::Red => self.red.push(player_name.clone()),
                Team::Blue => self.blue.push(player_name.clone()),
            }
            return Ok(());
        }
        Err("You cannot be added to a team cause you are already in one or the game already started.".to_string())
    }

    pub fn team_of(&self, name: &String) -> Option<Team> {
        if self.blue.contains(name) {
            return Some(Team::Blue);
        } else if self.red.contains(name) {
            return Some(Team::Red);
        } else {
            return None;
        }
    }

    // TODO je crois qu'il y a un gros probleme la dessus attention. A revoir ASAP avec Jsam ou paul
    // Aurait plus sa place dans World data aussi.
    pub fn is_a_npc(name: &String, world: &WorldData) -> bool {
        match world.get_player(name) {
            Ok(player) => {
                if player.is_playable() {
                    return false;
                } else {
                    return true;
                }
            }
            Err(_) => {
                return true;
            }
        }
    }

    // TODO faire une verif dans la commande avant de trigger le switch
    pub fn switch_ready(&mut self, name: &String) {
        if self.ready.contains(&name) {
            self.ready.retain(|n| n != name);
        } else {
            self.ready.push(name.clone());
        }
    }

    pub fn is_everyone_ready(&self, world: &WorldData) -> bool {
        // TODO pour l'instant on va juste attendre que tout le monde soit ready

        self.red
            .iter()
            .chain(self.blue.iter())
            .filter(|name| !Self::is_a_npc(name, world))
            .all(|name| self.ready.contains(name))
    }

    // TODO je crois qu'il y a un gros probleme la dessus attention a get_player (est ce qu'il check les npc ou pas ???). A revoir ASAP avec Jsam ou paul
    // Aurait plus sa place dans World data aussi.
    pub fn get_turn_order(
        world: &WorldData,
        red: Vec<String>,
        blue: Vec<String>,
    ) -> Result<Vec<String>, String> {
        let entities: Vec<&Entity> = blue // TODO remettre en mut pour le trier
            .iter()
            .chain(red.iter())
            .map(|name| world.get_player(name))
            .collect::<Result<Vec<_>, String>>()?;

        // TODO comparer les states de vitesses et trier en fonction.

        let turn_order: Vec<String> = entities.iter().map(|entity| entity.get_name()).collect();

        Ok(turn_order)
    }

    pub fn start(&mut self, turn_order: Vec<String>) -> Result<(), &str> {
        if self.status == Status::WAITING4START {
            self.status = Status::RUNNING;
            self.turn_order = turn_order;
        } else {
            return Err("Cannot start a game not waiting for launch.");
        }
        Ok(())
    }

    pub fn current_player(&self) -> Option<&String> {
        if self.turn_order.len() > 0 {
            return Some(&self.turn_order[self.player_turn]);
        }
        return None;
    }

    pub fn is_turn_of(&self, name: &String) -> bool {
        return self.current_player() == Some(name);
    }

    pub fn is_npc_turn(&self, world: &WorldData) -> bool {
        self.current_player()
            .is_some_and(|name| Self::is_a_npc(name, world))
    }

    pub fn set_next_player_turn(&mut self) {
        if self.turn_order.len() != 0 {
            self.player_turn = (self.player_turn + 1) % self.turn_order.len()
        }
        if self.player_turn == 0 {
            self.turn_nb += 1;
        }
    }

    pub fn remove_from_turn_order(&mut self, player_name: &String) {
        if self.turn_order.contains(&player_name) {
            if self.current_player() == Some(&player_name)
                && self.turn_order.len() - 1 == self.player_turn
            {
                self.set_next_player_turn();
            } else if self.turn_order.iter().position(|name| name == player_name)
                < Some(self.player_turn)
            {
                self.player_turn -= 1;
            }
            self.turn_order.retain(|name| name != player_name);
        }
    }

    pub fn leave_fight(&mut self, player_name: &String) {
        self.remove_from_turn_order(&player_name);
        self.ready.retain(|name| name != player_name);
        self.red.retain(|name| name != player_name);
        self.blue.retain(|name| name != player_name);
    }

    pub fn check_end(&mut self) {
        if self.status != Status::RUNNING {
            return;
        }
        if self.red.iter().all(|name| !self.turn_order.contains(name)) {
            self.status = Status::BLUEWIN
        }
        if self.blue.iter().all(|name| !self.turn_order.contains(name)) {
            self.status = Status::REDWIN
        }
    }
}
