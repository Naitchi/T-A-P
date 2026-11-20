use std::collections::HashMap;

use super::super::struct_fight_private::FightPrivate;
use super::super::struct_world_data::WorldData;
use crate::protocol::struct_commands::Command;
use rand::Rng;
use shared::protocol::ProtocolError;
use shared::protocol::{
    AttackResult, CommandValue, PlayerInitFight, PlayerJoinFight, ServerEvent,
    StatusResult,
};
use shared::struct_fight::{Fight, Status, Team};
use uuid::Uuid;

// TODO formule de degats a definir (stats d'attaque/defense, critiques etc etc)
// Pour l'instant tout le monde fait le meme nombre de degats. a changer une fois qu'on aura des stats
const PLACEHOLDER_DAMAGE: i32 = 10;

impl WorldData {
    pub fn cmd_attack(
        &mut self,
        command: &mut Command,
    ) -> Result<(CommandValue, Option<Vec<ServerEvent>>), ProtocolError> {
        if command.parameters.is_empty() || command.parameters.len() > 2 {
            return Err(ProtocolError::InvalidArguments);
        }

        let mut result: (CommandValue, Option<Vec<ServerEvent>>) =
            match command.parameters[0].as_str() {
                "JOIN" => self.cmd_attack_join(command),
                "READY" => self.cmd_attack_ready(command, true),
                "UNREADY" => self.cmd_attack_ready(command, false),
                "FLEE" => self.cmd_attack_flee(command),
                "TARGET" => self.cmd_attack_npc(command),
                _ => self.cmd_attack_init(command),
            }?;
        if let Some(events) = result.1.as_mut() {
            let f_id = self
                .fight_id_of(&command.username)
                .ok_or(ProtocolError::internal("Err fight unknown"))?;
            let event = self.update_fight(&f_id)?;
            events.push(event);
        } else {
            let mut events = Vec::new();
            let f_id = self
                .fight_id_of(&command.username)
                .ok_or(ProtocolError::internal("Err fight unknown"))?;
            let event = self.update_fight(&f_id)?;
            events.push(event);
            result.1 = Some(events);
        };
        Ok(result)
    }

    pub fn get_info_for_client(&self, fight: &FightPrivate) -> Fight {
        let states_of = |team: &Vec<String>| {
            team.iter()
                .filter_map(|name| self.get_entity(name).ok())
                .map(|entity| entity.get_state())
                .collect()
        };
        let result = Fight {
            id: fight.id(),
            status: fight.status().clone(),
            turn_nb: fight.turn_nb().clone(),
            player_turn: fight.current_player().cloned(),
            red: states_of(&fight.red()),
            blue: states_of(&fight.blue()),
        };
        result
    }

    fn cmd_attack_init(
        &mut self,
        command: &Command,
    ) -> Result<(CommandValue, Option<Vec<ServerEvent>>), ProtocolError> {
        if command.parameters.len() != 1 {
            return Err(ProtocolError::InvalidArguments);
        }
        let player_name = command.username.clone();
        let npc_id = Uuid::parse_str(&command.parameters[0])
            .map_err(|_| ProtocolError::NpcNotFound)?;
        self.check_can_attack(&player_name, &npc_id)?;
        // les combats rangent encore joueurs et pnj en String
        let npc_id = npc_id.to_string();

        let entity_player = self.get_entity(&player_name)?;
        let room_name = &entity_player.get_location();
        let mut players_in_room = self.get_room_players(room_name);
        let idx = players_in_room
            .iter()
            .position(|p| *p == player_name)
            .ok_or(ProtocolError::internal("Err player not in room"))?;
        players_in_room.remove(idx);
        let player_init_fight = PlayerInitFight {
            player_name: player_name.clone(),
            players_in_room: players_in_room,
        };
        let fight = self.new_fight_against(&player_name, &npc_id)?;
        let mut events: Vec<ServerEvent> = Vec::new();
        if just_created {
            // TODO
            let entity_player = self.get_entity(&player_name)?;
            let entity_target = self.get_entity(&npc_id)?;
            let room_name = &entity_player.get_location();
            let mut players_in_room = self.get_room_players(room_name);
            let idx = players_in_room
                .iter()
                .position(|p| *p == player_name)
                .ok_or(ProtocolError::internal(
                "Err player not in room",
            ))?;
            players_in_room.remove(idx);
            let attacker_hp = entity_player.get_hp()?;
            let target_hp = entity_target.get_hp()?;
            let result = AttackResult {
                attacker_hp: *attacker_hp,
                target_hp: *target_hp,
                damage: 0,
                status: "waiting".to_string(),
            };
            let player_init_fight = PlayerInitFight {
                player_name: entity_player.get_name(),
                players_in_room,
            };
            self.store_or_finish(fight);
            let event = ServerEvent::InitFight(player_init_fight);
            events.push(event);
            return Ok((CommandValue::AttackValue(result), Some(events)));
        }
        let in_group = self
            .players_state
            .get(&player_name)
            .is_some_and(|player| player.get_group().is_some());
        let counts_as_ready = !(just_created && in_group);

    fn cmd_attack_npc(
        &mut self,
        command: &Command,
    ) -> Result<(CommandValue, Option<Vec<ServerEvent>>), ProtocolError> {
        if command.parameters.len() != 2 {
            return Err(ProtocolError::InvalidArguments);
        }

        let player_name = command.username.clone();
        let fight_id = self
            .fight_id_of(&player_name)
            .ok_or(ProtocolError::NotInFight)?;
        let npc_id = Uuid::parse_str(&command.parameters[1])
            .map_err(|_| ProtocolError::NpcNotFound)?;
        self.check_can_attack(&player_name, &npc_id)?;
        let npc_id = npc_id.to_string();
        let mut fight = self
            .fights_state
            .remove(&fight_id)
            .ok_or(ProtocolError::internal("Err fight unknown"))?;

        let result = self.attack_in_fight(&mut fight, &player_name, &npc_id);
        self.store_or_finish(fight);
        result
    }

    // ATTACK JOIN <joueur> : rejoindre le combat d'un joueur de la meme salle
    fn cmd_attack_join(
        &mut self,
        command: &Command,
    ) -> Result<(CommandValue, Option<Vec<ServerEvent>>), ProtocolError> {
        if command.parameters.len() != 2 {
            return Err(ProtocolError::InvalidArguments);
        }
        let player_name = command.username.clone();
        let target_name = command.parameters[1].clone();
        if self.fight_id_of(&player_name).is_some() {
            return Err(ProtocolError::AlreadyInFight);
        }
        let player_room = self
            .players_state
            .get(&player_name)
            .ok_or(ProtocolError::internal("Err username unknown"))?
            .get_location_key();
        let target_room = self
            .players_state
            .get(&target_name)
            .ok_or(ProtocolError::PlayerNotFound)?
            .get_location_key();
        if player_room != target_room {
            return Err(ProtocolError::PlayerNotFound);
        }
        let fight_id = self
            .fight_id_of(&target_name)
            .ok_or(ProtocolError::TargetNotInFight)?;
        let team = self
            .fights_state
            .get(&fight_id)
            .and_then(|fight| fight.team_of(&target_name))
            .ok_or(ProtocolError::TargetNotInFight)?;

        let mut fight = self
            .fights_state
            .remove(&fight_id)
            .ok_or(ProtocolError::internal("Err fight unknown"))?;

        let members_in = fight.members();
        let mut players_in = Vec::new();
        for m in members_in {
            if self.players_state.get(&m).is_none() {
                continue;
            } else {
                players_in.push(m.clone());
            }
        }
        let joined = fight.add_in_team(&player_name, team);
        if joined.is_ok() {
            if let Some(player) = self.players_state.get_mut(&player_name) {
                player.set_fighting(true);
            }
        }
        let info = self.get_info_for_client(&fight);
        self.store_or_finish(fight);
        joined?;
        let mut events = Vec::new();
        let event = ServerEvent::JoinFight(PlayerJoinFight {
            player_name: command.username.clone(),
            players: players_in,
        });
        events.push(event);
        Ok((CommandValue::FightValue(info), Some(events)))
    }

    fn cmd_attack_ready(
        &mut self,
        command: &Command,
        ready: bool,
    ) -> Result<(CommandValue, Option<Vec<ServerEvent>>), ProtocolError> {
        if command.parameters.len() != 1 {
            return Err(ProtocolError::InvalidArguments);
        }
        let player_name = command.username.clone();
        let fight_id = self
            .fight_id_of(&player_name)
            .ok_or(ProtocolError::NotInFight)?;
        let mut fight = self
            .fights_state
            .remove(&fight_id)
            .ok_or(ProtocolError::internal("Err fight unknown"))?;
        if *fight.status() != Status::WAITING4START {
            self.store_or_finish(fight);
            return Err(ProtocolError::FightAlreadyStarted);
        }
        if fight.is_ready(&player_name) != ready {
            fight.switch_ready(&player_name);
        }
        let started = self.try_start(&mut fight);
        let info = self.get_info_for_client(&fight);
        self.store_or_finish(fight);
        started?;
        Ok((CommandValue::FightValue(info), None))
    }

    fn cmd_attack_flee(
        &mut self,
        command: &Command,
    ) -> Result<(CommandValue, Option<Vec<ServerEvent>>), ProtocolError> {
        if command.parameters.len() != 1 {
            return Err(ProtocolError::InvalidArguments);
        }
        let player_name = command.username.clone();
        let fight_id = self
            .fight_id_of(&player_name)
            .ok_or(ProtocolError::NotInFight)?;
        let mut fight = self
            .fights_state
            .remove(&fight_id)
            .ok_or(ProtocolError::internal("Err fight unknown"))?;
        let result = self.flee_from_fight(&mut fight, &player_name);
        self.store_or_finish(fight);
        result
    }

    fn flee_from_fight(
        &mut self,
        fight: &mut FightPrivate,
        player_name: &String,
    ) -> Result<(CommandValue, Option<Vec<ServerEvent>>), ProtocolError> {
        if *fight.status() != Status::RUNNING {
            return Err(ProtocolError::FightNotStarted);
        }
        if !fight.is_turn_of(player_name) {
            return Err(ProtocolError::NotYourTurn);
        }
        // TODO voir pour que la stat de vitesse scale la dessus. ou pas
        if !rand::thread_rng().gen_bool(0.5) {
            fight.set_next_player_turn();
            self.play_npc_turns(fight)?;
            return Ok((self.flee_answer(fight, player_name, false)?, None));
        }
        fight.leave_fight(player_name);
        if let Ok(player) = self.get_entity_mut(player_name) {
            player.set_fighting(false);
        }
        fight.check_end();
        self.play_npc_turns(fight)?;
        Ok((self.flee_answer(fight, player_name, true)?, None))
    }

    pub fn leave_current_fight(&mut self, name: &str) {
        let Some(fight_id) = self.fight_id_of(name) else {
            return;
        };
        let Some(mut fight) = self.fights_state.remove(&fight_id) else {
            return;
        };
        fight.leave_fight(&name.to_string());
        if let Ok(entity) = self.get_entity_mut(name) {
            entity.set_fighting(false);
        }
        fight.check_end();

        let _ = self.try_start(&mut fight);
        let _ = self.play_npc_turns(&mut fight);
        self.store_or_finish(fight);
    }

    // TODO revoir si on peut attaquer n'importe qui ou pas pour l'instant non
    fn check_can_attack(
        &self,
        player_name: &str,
        npc_id: &Uuid,
    ) -> Result<(), ProtocolError> {
        let player = self
            .players_state
            .get(player_name)
            .ok_or(ProtocolError::internal("Err username unknown"))?;
        println!("debug keys pnj states {:#?}", self.pnj_state.keys());
        let npc = self
            .pnj_state
            .get(npc_id)
            .ok_or(ProtocolError::NpcNotFound)?;
        if npc.get_location_key() != player.get_location_key() {
            return Err(ProtocolError::NpcNotFound);
        }
        let is_enemy = self
            .world_config
            .npcs
            .values()
            .find(|definition| definition.name == npc.get_name())
            .is_some_and(|definition| definition.enemy);
        if !is_enemy {
            return Err(ProtocolError::NpcNotHostile);
        }
        let npc_hp = npc.get_hp()?;
        if *npc_hp <= 0 {
            return Err(ProtocolError::NpcNotFound);
        }
        Ok(())
    }

    fn new_fight_against(
        &mut self,
        player_name: &String,
        npc_id: &String,
    ) -> Result<FightPrivate, ProtocolError> {
        if self.fight_id_of(npc_id).is_some() {
            return Err(ProtocolError::NpcAlreadyInFight);
        }
        let entity_player = self.get_entity(player_name)?;
        let mut fight = FightPrivate::new_fight(entity_player.get_location());
        fight.add_in_team(player_name, Team::Red)?;
        fight.add_in_team(npc_id, Team::Blue)?;
        self.get_entity_mut(player_name)?.set_fighting(true);
        self.get_entity_mut(npc_id)?.set_fighting(true);
        Ok(fight)
    }

    fn attack_in_fight(
        &mut self,
        fight: &mut FightPrivate,
        player_name: &String,
        npc_id: &String,
        // counts_as_ready: bool,
    ) -> Result<(CommandValue, Option<Vec<ServerEvent>>), ProtocolError> {
        if *fight.status() == Status::WAITING4START {
            if counts_as_ready && !fight.is_ready(player_name) {
                fight.switch_ready(player_name);
            }
            self.try_start(fight)?;
            if *fight.status() == Status::WAITING4START {
                return Ok((
                    self.attack_answer(fight, player_name, npc_id, 0)?,
                    None,
                ));
            }
        }
        // self.try_start(fight)?;
        // if *fight.status() == Status::WAITING4START {
        //     return Ok((
        //         self.attack_answer(fight, player_name, npc_id, 0),
        //         None,
        //     ));
        // }

        if fight.is_over() || fight.team_of(player_name).is_none() {
            return Ok((
                self.attack_answer(fight, player_name, npc_id, 0)?,
                None,
            ));
        }
        if !fight.is_turn_of(player_name) {
            return Err(ProtocolError::NotYourTurn);
        }

        let damage = self.hit(fight, player_name, npc_id)?;
        fight.set_next_player_turn();
        fight.check_end();
        self.play_npc_turns(fight)?;
        Ok((self.attack_answer(fight, player_name, npc_id, damage)?, None))
    }

    fn try_start(
        &mut self,
        fight: &mut FightPrivate,
    ) -> Result<(), ProtocolError> {
        if *fight.status() == Status::WAITING4START
            && fight.is_everyone_ready(self)
        {
            let turn_order =
                FightPrivate::get_turn_order(self, fight.red(), fight.blue())?;
            fight.start(turn_order)?;
            self.play_npc_turns(fight)?;
        }
        Ok(())
    }

    fn play_npc_turns(
        &mut self,
        fight: &mut FightPrivate,
    ) -> Result<(), ProtocolError> {
        while *fight.status() == Status::RUNNING && fight.is_npc_turn(self) {
            let npc_id = fight
                .current_player()
                .cloned()
                .ok_or(ProtocolError::internal("Err no current player"))?;
            if let Some(target) = fight.first_opponent_of(&npc_id) {
                self.hit(fight, &npc_id, &target)?;
            }
            fight.set_next_player_turn();
            fight.check_end();
        }
        Ok(())
    }

    fn hit(
        &mut self,
        fight: &mut FightPrivate,
        attacker: &str,
        target: &String,
    ) -> Result<i32, ProtocolError> {
        let damage = self.compute_damage(attacker, target);
        let spawn_name = self
            .world_config
            .world
            .locations
            .get("start")
            .ok_or(ProtocolError::internal("Err no start location"))?
            .name
            .clone();
        let mod_hp = HashMap::from([("hp".to_string(), damage)]);
        let target = self.get_entity_mut(target)?;
        let _ = target.apply_mod_stats(&mod_hp);
        let new_stats = target.get_stats();
        // TODO logger le resultat et le diffuser aux joueurs concernes
        let hp = new_stats.get("hp")
        .ok_or(ProtocolError::internal("Error entity without hp stat"))?;
        if hp.clone() < 1 {
            fight.leave_fight(&target.clone().get_id());
            let _ = target.respawn(&spawn_name, "start")?;
            // self.on_death(&target.get_id())?;
        }
        Ok(damage)
    }

    fn compute_damage(&self, _attacker: &str, _target: &str) -> i32 {
        // TODO formule de degats avec les stats de l'arme et du perso ou idk
        PLACEHOLDER_DAMAGE
    }

    fn on_death(&mut self, name: &String) -> Result<(), ProtocolError> {
        if self.players_state.contains_key(name) {
            let spawn_name = self
                .world_config
                .world
                .locations
                .get("start")
                .ok_or(ProtocolError::internal("Err no start location"))?
                .name
                .clone();
            let _ = self.get_entity_mut(name)?.respawn(&spawn_name, "start");
        } else {
            self.get_entity_mut(name)?.set_fighting(false);
        }
        Ok(())
    }

    fn store_or_finish(&mut self, fight: FightPrivate) -> Vec<ServerEvent> {
        let players_left = fight
            .members()
            .iter()
            .any(|name| self.players_state.contains_key(name));
        if !players_left {
            for name in fight.members() {
                if let Ok(entity) = self.get_entity_mut(&name) {
                    entity.set_fighting(false);
                }
            }
            return vec![];
        } else if fight.is_over() {
            let winner = match fight.status() {
                Status::BLUEWIN=> Team::Blue,
                _ => Team::Red,
            }
            let (players, npcs): (Vec<String>, Vec<String>) = fight
                .members()
                .into_iter()
                .partition(|name| self.players_state.contains_key(name));
            let mut loot: Vec<Item> = Vec::new();
            let won = fight.team_of(name) == Some(winner.clone());
            if won {
                if let Ok(player) = self.get_entity_mut(name);
                player.add_inventory(item.clone());
                if let Ok(event) = self.update_inventory(name) { events.push(event) }
            }
            // TODO envoye un recap de fin pour tout les joueurs
            // TODO respawn avec on_death ici.
        } else {
            self.fights_state.insert(fight.id(), fight);
            return vec![];
        }
    }

    fn attack_answer(
        &self,
        fight: &FightPrivate,
        player_name: &String,
        npc_id: &str,
        damage: i32,
    ) -> Result<CommandValue, ProtocolError> {
        let attacker_hp = self
            .get_entity(player_name)?
            .get_stats()
            .get("hp")
            .ok_or(ProtocolError::internal("Error entity dont have hp stat"))?
            .clone();
        let target_hp = self
            .get_entity(npc_id)?
            .get_stats()
            .get("hp")
            .ok_or(ProtocolError::internal("Error entity dont have hp stat"))?
            .clone();
        let status = match fight.status() {
            Status::WAITING4START => "waiting",
            Status::RUNNING if fight.team_of(player_name).is_some() => {
                "combat"
            }
            Status::RUNNING => "dead",
            Status::REDWIN if fight.team_of(player_name).is_some() => {
                "victory"
            }
            Status::REDWIN => "dead",
            Status::BLUEWIN => "defeat",
        };
        Ok(CommandValue::AttackValue(AttackResult {
            attacker_hp,
            target_hp,
            damage,
            status: status.to_string(),
        }))
    }

    // Reponse a ATTACK FLEE : les PV du joueur apres sa tentative.
    // TODO FLEE n'est pas dans la RFC : a documenter dans le README avec les valeurs de status
    fn flee_answer(
        &self,
        fight: &FightPrivate,
        player_name: &String,
        fled: bool,
    ) -> Result<CommandValue, ProtocolError>{
        // let (hp, max_hp) = self
        //     .get_entity(player_name)
        //     .map(|e| (e.get_hp(), e.get_hp_max()))
        //     .unwrap_or();
        let status = if fled {
            "fled"
        } else if fight.team_of(player_name).is_some() {
            "combat"
        } else {
            "dead"
        };
        let player = self.get_entity(player_name)?;
        Ok(CommandValue::StatusValue(StatusResult {
            stats: player.get_stats(),
            status: status.to_string(),
        }))
    }
}
