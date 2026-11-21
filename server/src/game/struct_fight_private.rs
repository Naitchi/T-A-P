use shared::protocol::{ProtocolError, ServerEvent};
use shared::struct_fight::{FightEffect, Status, Team};
use uuid::Uuid;

use crate::game::struct_world_data::WorldData;

#[derive(Debug)]
pub struct FightPrivate {
    id: Uuid,
    room: String, // room dans laquel se passe le fight
    turn_nb: u32,
    turn_order: Vec<String>,
    player_turn: usize,
    status: Status,
    red: Vec<String>, // player team
    blue: Vec<String>,
    ready: Vec<String>,
    log: Vec<ServerEvent>,
    effects: Vec<FightEffect>,
}

/*
    Commandes dans world_data_cmd/cmd_attack.rs :
     - ATTACK <pnj>          : commence un combat, ou attaque pendant son tour
     - ATTACK JOIN <joueur>  : rejoint le combat d'un joueur (avant qu'il commence)
     - ATTACK READY / UNREADY
     - ATTACK FLEE           : fuir, une chance sur deux pendant son tour
     - STATUS                : dans cmd_status.rs
    TODO si 50% des joueurs sont pret -> timer -> changement du status ? (je sais pas trop si c'est chiant a faire mais pour moi il faut des threads et tout)
    TODO un event pour prevenir les autres joueurs du combat (le serveur ne repond qu'a celui qui envoie la commande)
*/

impl FightPrivate {
    pub fn new_fight(room: String) -> FightPrivate {
        FightPrivate {
            id: Uuid::new_v4(),
            room,
            turn_nb: 1,
            status: Status::WAITING4START,
            red: Vec::new(),
            blue: Vec::new(),
            turn_order: Vec::new(),
            ready: Vec::new(),
            player_turn: 0,
            log: Vec::new(),
            effects: Vec::new(),
        }
    }

    pub fn effects(&self) -> &Vec<FightEffect> {
        &self.effects
    }

    pub fn set_effect(&mut self, effect: FightEffect) {
        self.effects.retain(|current| {
            current.target != effect.target || current.name != effect.name
        });
        self.effects.push(effect);
    }

    pub fn clear_effects(&mut self, target: &str) {
        self.effects.retain(|effect| effect.target != target);
    }

    pub fn tick_effects(&mut self, target: &str) -> Vec<FightEffect> {
        for effect in self.effects.iter_mut() {
            if effect.target == target {
                effect.turns = effect.turns.saturating_sub(1);
            }
        }
        let (ended, active) = std::mem::take(&mut self.effects)
            .into_iter()
            .partition(|effect| effect.turns == 0);
        self.effects = active;
        ended
    }

    pub fn add_log(&mut self, entry: ServerEvent) {
        self.log.push(entry);
    }

    pub fn take_log(&mut self) -> Vec<ServerEvent> {
        std::mem::take(&mut self.log)
    }

    pub fn room(&self) -> String {
        self.room.clone()
    }

    pub fn id(&self) -> String {
        self.id.to_string()
    }

    pub fn status(&self) -> &Status {
        &self.status
    }

    pub fn turn_nb(&self) -> &u32 {
        &self.turn_nb
    }

    pub fn is_over(&self) -> bool {
        self.status == Status::REDWIN || self.status == Status::BLUEWIN
    }

    pub fn red(&self) -> Vec<String> {
        self.red.clone()
    }

    pub fn blue(&self) -> Vec<String> {
        self.blue.clone()
    }

    pub fn members(&self) -> Vec<String> {
        self.red.iter().chain(self.blue.iter()).cloned().collect()
    }

    // pub fn get_info_for_client(&self, player_name: &str) -> Fight {
    //     let states_of = |team: &Vec<String>| {
    //         team.iter()
    //             .filter_map(|name| world.get_entity(name).ok())
    //             .map(|entity| entity.get_state())
    //             .collect()
    //     };
    //     Fight {
    //         id: self.id(),
    //         status: self.status.clone(),
    //         turn_nb: self.turn_nb,
    //         player_turn: self.current_player().cloned(),
    //         red: states_of(&self.red),
    //         blue: states_of(&self.blue),
    //     }
    // }

    pub fn add_in_team(
        &mut self,
        player_name: &String,
        team: Team,
    ) -> Result<(), ProtocolError> {
        println!("{:#?}", self);
        if self.team_of(player_name).is_none()
            && self.status == Status::WAITING4START
        {
            match team {
                Team::Red => self.red.push(player_name.clone()),
                Team::Blue => self.blue.push(player_name.clone()),
            }
            return Ok(());
        }
        Err(ProtocolError::FightAlreadyStarted)
    }

    pub fn team_of(&self, name: &String) -> Option<Team> {
        if self.blue.contains(name) {
            Some(Team::Blue)
        } else if self.red.contains(name) {
            Some(Team::Red)
        } else {
            None
        }
    }

    // Les pnj sont ranges par id dans WorldData::pnj_state, les joueurs dans players_state.
    // Aurait plus sa place dans World data aussi.
    pub fn is_a_npc(name: &String, world: &WorldData) -> bool {
        Uuid::parse_str(name)
            .is_ok_and(|npc_id| world.pnj_state.contains_key(&npc_id))
    }

    pub fn is_ready(&self, name: &String) -> bool {
        self.ready.contains(name)
    }

    pub fn switch_ready(&mut self, name: &String) {
        if self.ready.contains(name) {
            self.ready.retain(|n| n != name);
        } else {
            self.ready.push(name.clone());
        }
    }

    pub fn is_everyone_ready(&self, world: &WorldData) -> bool {
        self.red
            .iter()
            .chain(self.blue.iter())
            .filter(|name| !Self::is_a_npc(name, world))
            .all(|name| self.ready.contains(name))
    }

    // Aurait plus sa place dans World data aussi.
    pub fn get_turn_order(
        world: &WorldData,
        red: Vec<String>,
        blue: Vec<String>,
    ) -> Result<Vec<String>, ProtocolError> {
        let mut fighters: Vec<(String, i32, bool)> = Vec::new();
        for name in blue.iter().chain(red.iter()) {
            let entity = world.get_entity(name)?;
            let speed = entity.get_stats().get("speed").copied().unwrap_or(0);
            let is_player = world.players_state.contains_key(name);
            fighters.push((name.clone(), speed, is_player));
        }
        fighters.sort_by_key(|(_, speed, is_player)| {
            (std::cmp::Reverse(*speed), !*is_player)
        });
        Ok(fighters.into_iter().map(|(name, _, _)| name).collect())
    }

    pub fn start(
        &mut self,
        turn_order: Vec<String>,
    ) -> Result<(), ProtocolError> {
        if self.status == Status::WAITING4START {
            self.status = Status::RUNNING;
            self.turn_order = turn_order;
        } else {
            return Err(ProtocolError::internal(
                "Cannot start a game not waiting for launch.",
            ));
        }
        Ok(())
    }

    pub fn current_player(&self) -> Option<&String> {
        if !self.turn_order.is_empty() {
            return Some(&self.turn_order[self.player_turn]);
        }
        None
    }

    pub fn is_turn_of(&self, name: &String) -> bool {
        self.current_player() == Some(name)
    }

    pub fn is_npc_turn(&self, world: &WorldData) -> bool {
        self.current_player()
            .is_some_and(|name| Self::is_a_npc(name, world))
    }

    // TODO Fonction qui choisi la cible des pnj, a voir si on veut autrement (le plus faible, au hasard...)
    pub fn first_opponent_of(&self, name: &String) -> Option<String> {
        let opponents = match self.team_of(name)? {
            Team::Red => &self.blue,
            Team::Blue => &self.red,
        };
        opponents.first().cloned()
    }

    pub fn set_next_player_turn(&mut self) {
        if !self.turn_order.is_empty() {
            self.player_turn = (self.player_turn + 1) % self.turn_order.len()
        }
        if self.player_turn == 0 {
            self.turn_nb += 1;
        }
    }

    pub fn remove_from_turn_order(&mut self, player_name: &String) {
        if self.turn_order.contains(player_name) {
            if self.current_player() == Some(player_name)
                && self.turn_order.len() - 1 == self.player_turn
            {
                self.set_next_player_turn();
            } else if self
                .turn_order
                .iter()
                .position(|name| name == player_name)
                < Some(self.player_turn)
            {
                self.player_turn -= 1;
            }
            self.turn_order.retain(|name| name != player_name);
        }
    }

    pub fn leave_fight(&mut self, player_name: &String) {
        self.clear_effects(player_name);
        self.remove_from_turn_order(player_name);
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
