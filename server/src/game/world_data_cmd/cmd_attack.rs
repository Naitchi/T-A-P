use super::super::struct_fight_private::FightPrivate;
use super::super::struct_item::Item;
use super::super::struct_player::Entity;
use super::super::struct_world_config::Npc;
use super::super::struct_world_data::WorldData;
use crate::protocol::struct_commands::Command;
use rand::Rng;
use shared::entity_state::EntityState;
use shared::protocol::ProtocolError;
use shared::protocol::{
    AttackResult, CommandValue, FightLog, FightLogAction, FightResult, FightResultEnum,
    PlayerInitFight, PlayerJoinFight, PlayerRespawn, ServerEvent, StatusResult,
};
use shared::struct_fight::{Fight, FightEffect, Status, Team};
use uuid::Uuid;

const DEATH_GLARE_DEFENSE: i32 = -10;
const DEATH_GLARE_TURNS: u32 = 3;

enum PlayerAttack {
    Punch,
    DeathGlare,
}

impl PlayerAttack {
    fn parse(name: Option<&String>) -> Option<PlayerAttack> {
        match name.map(String::as_str) {
            None | Some("punch") => Some(PlayerAttack::Punch),
            Some("death_glare") => Some(PlayerAttack::DeathGlare),
            _ => None,
        }
    }
}

impl WorldData {
    pub fn cmd_attack(
        &mut self,
        command: &mut Command,
    ) -> Result<(CommandValue, Option<Vec<ServerEvent>>), ProtocolError> {
        if command.parameters.is_empty() || command.parameters.len() > 3 {
            return Err(ProtocolError::InvalidArguments);
        }

        let (value, events) = match command.parameters[0].as_str() {
            "JOIN" => self.cmd_attack_join(command),
            "READY" => self.cmd_attack_ready(command, true),
            "UNREADY" => self.cmd_attack_ready(command, false),
            "FLEE" => self.cmd_attack_flee(command),
            "TARGET" => self.cmd_attack_npc(command),
            _ => self.cmd_attack_init(command),
        }?;
        let mut events = events.unwrap_or_default();
        let f_id = self.fight_id_of(&command.username)?;
        events.push(self.update_fight(&f_id)?);
        Ok((value, Some(events)))
    }

    pub fn get_info_for_client(&self, fight: &FightPrivate) -> Result<Fight, ProtocolError> {
        let states_of = |team: &Vec<String>| -> Result<Vec<EntityState>, ProtocolError> {
            team.iter()
                .filter_map(|name| self.get_entity(name).ok())
                .map(|entity| -> Result<EntityState, ProtocolError> {
                    if entity.is_npc(){
                        self.get_entity_state(String::from(entity.get_id()).as_str())
                    }
                    else {
                        self.get_entity_state(&entity.get_name().as_str())
                    }
                })
                .collect()
        };
        let result = Fight {
            id: fight.id(),
            status: fight.status().clone(),
            turn_nb: fight.turn_nb().clone(),
            player_turn: fight.current_player().cloned(),
            red: states_of(&fight.red())?,
            blue: states_of(&fight.blue())?,
            effects: fight.effects().clone(),
        };
        Ok(result)
    }

    fn cmd_attack_init(
        &mut self,
        command: &Command,
    ) -> Result<(CommandValue, Option<Vec<ServerEvent>>), ProtocolError> {
        if command.parameters.len() != 1 {
            return Err(ProtocolError::InvalidArguments);
        }
        let player_name = command.username.clone();
        let npc_id =
            Uuid::parse_str(&command.parameters[0]).map_err(|_| ProtocolError::NpcNotFound)?;
        self.check_can_attack(&player_name, &npc_id)?;
        let npc_id = npc_id.to_string();

        let entity_player = self.get_entity(&player_name)?;
        // let mut players_in_room = self.get_players_in(&entity_player.get_location_id());
        let room_id = entity_player.get_location_id();
        let room = self.get_location(&room_id)?;
        let mut players_in_room = room.players_name.clone();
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
        let event = ServerEvent::InitFight(player_init_fight);
        events.push(event);
        let info_client = self.get_info_for_client(&fight)?;
        self.store_or_finish(fight)?;
        return Ok((CommandValue::FightValue(info_client), Some(events)));
    }

    fn cmd_attack_npc(
        &mut self,
        command: &Command,
    ) -> Result<(CommandValue, Option<Vec<ServerEvent>>), ProtocolError> {
        if !(2..=3).contains(&command.parameters.len()) {
            return Err(ProtocolError::InvalidArguments);
        }
        let attack = PlayerAttack::parse(command.parameters.get(2))
            .ok_or(ProtocolError::InvalidArguments)?;

        let player_name = command.username.clone();
        let fight_id = self.fight_id_of(&player_name)?;
        let npc_id = Uuid::parse_str(&command.parameters[1])
            .map_err(|_| ProtocolError::NpcNotFound)?;
        self.check_can_attack(&player_name, &npc_id)?;
        let npc_id = npc_id.to_string();
        let mut fight = self
            .fights_state
            .remove(&fight_id)
            .ok_or(ProtocolError::internal("Err fight unknown"))?;

        let result =
            self.attack_in_fight(&mut fight, &player_name, &npc_id, attack);
        let end_events = self.store_or_finish(fight)?;
        with_events(result, end_events)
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
        if self.fight_id_of(&player_name).is_ok() {
            return Err(ProtocolError::AlreadyInFight);
        }
        let player_room = self
            .get_entity(&player_name)?
            .get_location_id();
        let target_room = self
            .get_entity(&target_name)?
            .get_location_id();
        if player_room != target_room {
            return Err(ProtocolError::PlayerNotFound);
        }
        let fight_id = self.fight_id_of(&target_name)?;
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
            // if let Some(player) = self.players_state.get_mut(&player_name) {
            //     player.set_fighting(true);
            // }
            let player_mut = self.get_entity_mut(&player_name)?;
            player_mut.set_fighting(true);
        }
        let info = self.get_info_for_client(&fight)?;
        self.store_or_finish(fight)?;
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
        let fight_id = self.fight_id_of(&player_name)?;
        let mut fight = self
            .fights_state
            .remove(&fight_id)
            .ok_or(ProtocolError::internal("Err fight unknown"))?;
        if *fight.status() != Status::WAITING4START {
            self.store_or_finish(fight)?;
            return Err(ProtocolError::FightAlreadyStarted);
        }
        if fight.is_ready(&player_name) != ready {
            fight.switch_ready(&player_name);
        }
        let started = self.try_start(&mut fight);
        let info = self.get_info_for_client(&fight)?;
        let end_events = self.store_or_finish(fight)?;
        started?;
        Ok((CommandValue::FightValue(info), Some(end_events)))
    }

    fn cmd_attack_flee(
        &mut self,
        command: &Command,
    ) -> Result<(CommandValue, Option<Vec<ServerEvent>>), ProtocolError> {
        if command.parameters.len() != 1 {
            return Err(ProtocolError::InvalidArguments);
        }
        let player_name = command.username.clone();
        let fight_id = self.fight_id_of(&player_name)?;
        let mut fight = self
            .fights_state
            .remove(&fight_id)
            .ok_or(ProtocolError::internal("Err fight unknown"))?;
        let result = self.flee_from_fight(&mut fight, &player_name);
        let end_events = self.store_or_finish(fight)?;
        let mut result = with_events(result, end_events);
        let fled = !self.fight_id_of(&player_name).is_ok();
        if let Ok((_, Some(events))) = result.as_mut() {
            if fled && self.fights_state.contains_key(&fight_id) {
                events.push(self.update_fight(&fight_id)?);
            }
        }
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
        if !rand::thread_rng().gen_bool(0.5) {
            self.log_fight(fight, player_name, FightLogAction::FleeFailed);
            self.end_turn(fight)?;
            fight.check_end();
            self.play_npc_turns(fight)?;
            return Ok((self.flee_answer(fight, player_name, false)?, None));
        }
        self.log_fight(fight, player_name, FightLogAction::Fled);
        fight.leave_fight(player_name);
        if let Ok(player) = self.get_entity_mut(player_name) {
            player.set_fighting(false);
        }
        fight.check_end();
        self.play_npc_turns(fight)?;
        Ok((self.flee_answer(fight, player_name, true)?, None))
    }

    pub fn use_item_in_fight(
        &mut self,
        command: &Command,
    ) -> Result<(CommandValue, Option<Vec<ServerEvent>>), ProtocolError> {
        let player_name = command.username.clone();
        let fight_id = self.fight_id_of(&player_name)?;
        let mut fight = self
            .fights_state
            .remove(&fight_id)
            .ok_or(ProtocolError::internal("Err fight unknown"))?;
        let result = self.use_item_on_turn(&mut fight, command);
        let end_events = self.store_or_finish(fight)?;
        let mut result = with_events(result, end_events);
        if let Ok((_, Some(events))) = result.as_mut() {
            if let Ok(event) = self.update_inventory(&player_name) {
                events.push(event);
            }
            if self.fights_state.contains_key(&fight_id) {
                events.push(self.update_fight(&fight_id)?);
            }
        }
        result
    }

    fn use_item_on_turn(
        &mut self,
        fight: &mut FightPrivate,
        command: &Command,
    ) -> Result<(CommandValue, Option<Vec<ServerEvent>>), ProtocolError> {
        let player_name = &command.username;
        let target_id = &command.parameters[1];
        if *fight.status() != Status::RUNNING {
            return Err(ProtocolError::FightNotStarted);
        }
        if !fight.is_turn_of(player_name) {
            return Err(ProtocolError::NotYourTurn);
        }
        if fight.team_of(target_id).is_none() {
            return Err(ProtocolError::TargetNotFound);
        }
        let used = self.use_item_logged(command)?;
        self.log_fight(fight, player_name, used.action);
        if let Some(effect) = used.effect {
            let effect = FightEffect {
                target: target_id.clone(),
                name: effect.name,
                stat: effect.stat,
                amount: effect.amount,
                turns: effect.turns,
            };
            self.add_effect(fight, player_name, effect)?;
        }
        self.end_turn(fight)?;
        fight.check_end();
        self.play_npc_turns(fight)?;
        Ok(used.result)
    }

    pub fn leave_current_fight(&mut self, name: &str) -> Result<Vec<ServerEvent>, ProtocolError> {
        let Ok(fight_id) = self.fight_id_of(name) else {
            return Ok(vec![]);
        };
        let Some(mut fight) = self.fights_state.remove(&fight_id) else {
            return Ok(vec![]);
        };
        fight.leave_fight(&name.to_string());
        if let Ok(entity) = self.get_entity_mut(name) {
            entity.set_fighting(false);
        }
        fight.check_end();

        let _ = self.try_start(&mut fight);
        let _ = self.play_npc_turns(&mut fight);
        let mut events = self.store_or_finish(fight)?;
        if self.fights_state.contains_key(&fight_id) {
            if let Ok(event) = self.update_fight(&fight_id) {
                events.push(event);
            }
        }
        Ok(events)
    }

    // TODO revoir si on peut attaquer n'importe qui ou pas pour l'instant non
    fn check_can_attack(
        &self,
        player_name: &str,
        npc_id: &Uuid,
    ) -> Result<(), ProtocolError> {
        let player = self.get_entity(player_name)?;
        let npc_id_str = String::from(npc_id.clone());
        let npc = self.get_entity(&npc_id_str)?;
        if npc.get_location_id() != player.get_location_id() {
            return Err(ProtocolError::NpcNotFound);
        }
        let is_enemy = self
            .npc_definition(npc)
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

    fn npc_definition(&self, npc: &Entity) -> Option<&Npc> {
        self.world_config.npcs.get(&npc.get_npc_type())
    }

    fn loot_of(&self, npcs: &[String]) -> Vec<(String, Item)> {
        let mut loot = Vec::new();
        for name in npcs {
            let Some(definition) = self
                .get_entity(name)
                .ok()
                .and_then(|npc| self.npc_definition(npc))
            else {
                continue;
            };
            for (key, count) in definition.stats.inventory.iter() {
                if let Some(item) = self.world_config.items.get(key) {
                    for _ in 0..*count {
                        loot.push((key.clone(), item.clone()));
                    }
                }
            }
        }
        loot
    }

    fn new_fight_against(
        &mut self,
        player_name: &String,
        npc_id: &String,
    ) -> Result<FightPrivate, ProtocolError> {
        if self.fight_id_of(npc_id).is_ok() {
            return Err(ProtocolError::NpcAlreadyInFight);
        }
        let entity_player = self.get_entity(player_name)?;
        let mut fight = FightPrivate::new_fight(entity_player.get_location(), entity_player.get_location_id());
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
        attack: PlayerAttack,
    ) -> Result<(CommandValue, Option<Vec<ServerEvent>>), ProtocolError> {
        if *fight.status() != Status::RUNNING {
            return Err(ProtocolError::FightNotStarted);
        }
        if !fight.is_turn_of(player_name) {
            return Err(ProtocolError::NotYourTurn);
        }

        let damage = match attack {
            PlayerAttack::Punch => self.hit(fight, player_name, npc_id)?,
            PlayerAttack::DeathGlare => {
                let effect = FightEffect {
                    target: npc_id.clone(),
                    name: "Death glare".to_string(),
                    stat: "defense".to_string(),
                    amount: DEATH_GLARE_DEFENSE,
                    turns: DEATH_GLARE_TURNS,
                };
                self.add_effect(fight, player_name, effect)?;
                0
            }
        };
        self.end_turn(fight)?;
        fight.check_end();
        self.play_npc_turns(fight)?;
        Ok((
            self.attack_answer(fight, player_name, npc_id, damage)?,
            None,
        ))
    }

    fn try_start(&mut self, fight: &mut FightPrivate) -> Result<(), ProtocolError> {
        if *fight.status() == Status::WAITING4START && fight.is_everyone_ready(self) {
            let turn_order = FightPrivate::get_turn_order(self, fight.red(), fight.blue())?;
            fight.start(turn_order)?;
            self.play_npc_turns(fight)?;
        }
        Ok(())
    }

    fn play_npc_turns(&mut self, fight: &mut FightPrivate) -> Result<(), ProtocolError> {
        while *fight.status() == Status::RUNNING && fight.is_npc_turn(self) {
            let npc_id = fight
                .current_player()
                .cloned()
                .ok_or(ProtocolError::internal("Err no current player"))?;
            if let Some(target) = fight.first_opponent_of(&npc_id) {
                self.hit(fight, &npc_id, &target)?;
            }
            self.end_turn(fight)?;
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
        let damage = self.compute_damage(fight, attacker, target);
        let is_dead = self.get_entity_mut(target)?.modif_hp(-damage);
        let target_name = self.get_entity(target)?.get_name();
        self.log_fight(
            fight,
            attacker,
            FightLogAction::Hit {
                target: target_name,
                damage,
            },
        );
        if is_dead {
            self.kill(fight, target)?;
        }
        Ok(damage)
    }

    fn kill(&mut self, fight: &mut FightPrivate, target: &String) -> Result<(), ProtocolError> {
        self.log_fight(fight, target, FightLogAction::Death);
        fight.clear_effects(target);
        fight.remove_from_turn_order(target);
        for event in self.on_death(target)? {
            fight.add_log(event);
        }
        Ok(())
    }

    fn log_fight(&self, fight: &mut FightPrivate, actor: &str, action: FightLogAction) {
        let players = fight
            .members()
            .into_iter()
            .filter(|name| self.players_state.contains_key(name))
            .collect();
        let actor = self
            .get_entity(actor)
            .map(|entity| entity.get_name())
            .unwrap_or(actor.to_string());
        fight.add_log(ServerEvent::FightLog(FightLog {
            players,
            actor,
            action,
        }));
    }

    fn compute_damage(&self, fight: &FightPrivate, attacker: &str, target: &str) -> i32 {
        let attack = self.effective_stat(fight, attacker, "attack").max(0);
        let defense = self.effective_stat(fight, target, "defense").max(0);
        (attack * 20 / (10 + defense)).max(1)
    }

    fn effective_stat(&self, fight: &FightPrivate, id: &str, stat: &str) -> i32 {
        let base = self
            .get_entity(id)
            .ok()
            .and_then(|entity| entity.get_stats().get(stat).copied())
            .unwrap_or(0);
        let bonus: i32 = fight
            .effects()
            .iter()
            .filter(|effect| effect.target == id && effect.stat == stat)
            .map(|effect| effect.amount)
            .sum();
        base + bonus
    }

    fn add_effect(
        &self,
        fight: &mut FightPrivate,
        actor: &str,
        effect: FightEffect,
    ) -> Result<(), ProtocolError> {
        let action = FightLogAction::Effect {
            target: self.get_entity(&effect.target)?.get_name(),
            effect: effect.name.clone(),
            stat: effect.stat.clone(),
            amount: effect.amount,
            turns: effect.turns,
        };
        fight.set_effect(effect);
        self.log_fight(fight, actor, action);
        Ok(())
    }

    fn end_turn(&mut self, fight: &mut FightPrivate) -> Result<(), ProtocolError> {
        let Some(current) = fight.current_player().cloned() else {
            fight.set_next_player_turn();
            return Ok(());
        };
        let over_time: Vec<FightEffect> = fight
            .effects()
            .iter()
            .filter(|effect| effect.target == current && effect.stat == "hp")
            .cloned()
            .collect();
        for effect in over_time {
            let dead = self.get_entity_mut(&current)?.modif_hp(effect.amount);
            self.log_fight(
                fight,
                &current,
                FightLogAction::EffectTick {
                    effect: effect.name,
                    amount: effect.amount,
                },
            );
            if dead {
                return self.kill(fight, &current);
            }
        }
        for effect in fight.tick_effects(&current) {
            self.log_fight(
                fight,
                &current,
                FightLogAction::EffectEnded {
                    effect: effect.name,
                },
            );
        }
        fight.set_next_player_turn();
        Ok(())
    }

    fn on_death(&mut self, name: &String) -> Result<Vec<ServerEvent>, ProtocolError> {
        let mut events = Vec::new();
        if self.players_state.contains_key(name) {
            let (spawn_id, spawn) = self
            .locations_state
            .iter()
            .find(|(_, loc)| loc.name == "entrance")
            .ok_or(ProtocolError::internal("Error, entrance location not found"))?;
            let spawn_id_clone = spawn_id.clone();
            let spawn_name = spawn.name.clone();
            let player = self.get_entity_mut(name)?;
            let old_room_id = player.get_location_id();
            player.respawn(&spawn_name, &spawn_id_clone)?;
            let hp = *player.get_hp()?;
            events.push(ServerEvent::Respawn(PlayerRespawn {
                player_name: name.clone(),
                room: spawn_name,
                hp,
            }));
            // if old_room_id != "start" {
            if old_room_id != spawn_id_clone {
                if let Ok(event) = self.update_room(&old_room_id) {
                    events.push(event);
                }
            }
            if let Ok(event) = self.update_room(&spawn_id_clone) {
                events.push(event);
            }
        } else {
            let npc = self.get_entity_mut(name)?;
            npc.set_fighting(false);
            let room_id = npc.get_location_id();
            let npc_id = npc.get_id();
            // npc.set_location("", "");
            if let Some(location) = self.locations_state.get_mut(&room_id) {
                location.npcs_id.retain(|id| *id != npc_id);
            }
        }
        Ok(events)
    }

    fn store_or_finish(&mut self, mut fight: FightPrivate) -> Result<Vec<ServerEvent>, ProtocolError> {
        let mut events = fight.take_log();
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
            return Ok(events);
        } else if fight.is_over() {
            events.push(ServerEvent::UpdateFight(self.get_info_for_client(&fight)?));
            let winner = match fight.status() {
                Status::BLUEWIN => Team::Blue,
                _ => Team::Red,
            };
            let (players, npcs): (Vec<String>, Vec<String>) = fight
                .members()
                .into_iter()
                .partition(|name| self.players_state.contains_key(name));
            let losers: Vec<String> = npcs
                .into_iter()
                .filter(|name| fight.team_of(name) != Some(winner.clone()))
                .collect();
            let mut enemies_name: Vec<String> = vec![];
            for id_str in losers.iter() {
                let id = match Uuid::parse_str(id_str) {
                    Ok(n) => n,
                    Err(_) => continue,
                };
                let enemy_name = match self.pnj_state.get(&id) {
                    Some(enemy) => enemy.get_name(),
                    None => continue,
                };
                enemies_name.push(enemy_name)
            }
            let loot = self.loot_of(&losers);
            for name in players {
                let won = fight.team_of(&name) == Some(winner.clone());
                let mut reward = Vec::new();
                if won {
                    for (_, template) in loot.iter() {
                        let item = template.copy();
                        let item_id = item.id.clone();
                        reward.push(item.name.clone());
                        self.items_state.insert(item_id.clone(), item);
                        // self.dict_items_id_key
                        //     .insert(item.id.clone(), key.clone());
                        // self.update_data_item(item.clone());
                        if let Ok(player) = self.get_entity_mut(&name) {
                            player.add_inventory(item_id.clone());
                        }
                    }
                    if !reward.is_empty() {
                        if let Ok(event) = self.update_inventory(&name) {
                            events.push(event);
                        }
                    }
                }
                events.push(ServerEvent::PlayerReward(FightResult {
                    player_name: name.clone(),
                    result: if won {
                        FightResultEnum::Win
                    } else {
                        FightResultEnum::Lose
                    },
                    reward,
                    quests_advancement: vec![],
                }));
            }
            for name in fight.members() {
                if let Ok(entity) = self.get_entity_mut(&name) {
                    entity.set_fighting(false);
                }
            }
            // if let Some(room_id) = self.get_location(&fight.room_id()) {
            //     if let Ok(event) = self.update_room(&room_id.clone()) {
            //         events.push(event);
            //     }
            // }
            let event = self.update_room(&fight.room_id())?;
            events.push(event);
            return Ok(events);
        } else {
            self.fights_state.insert(fight.id(), fight);
            return Ok(events);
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
            Status::RUNNING if fight.team_of(player_name).is_some() => "combat",
            Status::RUNNING => "dead",
            Status::REDWIN if fight.team_of(player_name).is_some() => "victory",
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
    fn flee_answer(
        &self,
        fight: &FightPrivate,
        player_name: &String,
        fled: bool,
    ) -> Result<CommandValue, ProtocolError> {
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

fn with_events(
    result: Result<(CommandValue, Option<Vec<ServerEvent>>), ProtocolError>,
    extra: Vec<ServerEvent>,
) -> Result<(CommandValue, Option<Vec<ServerEvent>>), ProtocolError> {
    let (value, events) = result?;
    let mut events = events.unwrap_or_default();
    events.extend(extra);
    Ok((value, Some(events)))
}
