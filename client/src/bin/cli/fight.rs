use crate::app::{
    to_options, App, FightAction, Select, SelectOption, ShowFight, Step,
};
use crate::input::move_cursor;
use client::net::send_command_to_serv;
use crossterm::event::KeyCode;
use shared::struct_fight::{Fight, Status, Team};

const ACTIONS: [&str; 3] = ["Attack", "Items", "Flee"];
// TODO en dur le serveur a pas encore d'attaques mais le but des attacks serait de check les items equiper et faire des competences en consequences
const ATTACKS: [&str; 4] =
    ["Spike Slash", "Shield", "Death glare", "Spike Strike"];

impl App {
    pub fn update_fight_screen(&mut self, fight: Fight) {
        let new_fight = self.data.fight.is_none();
        if new_fight {
            self.fight = ShowFight::default();
        }
        self.data.fight = Some(fight);

        let step = self.step_from_fight();
        if new_fight || step != self.fight.step {
            self.go_to_step(step);
        }
    }

    fn step_from_fight(&self) -> Step {
        let Some(fight) = &self.data.fight else {
            return self.fight.step.clone();
        };
        let my_turn = fight.player_turn.as_deref()
            == Some(self.connection.username.as_str());

        match fight.status {
            Status::WAITING4START => Step::WaitingForStart,
            Status::RUNNING if my_turn => match self.fight.step.clone() {
                Step::WaitTurn | Step::WaitingForStart => Step::SelectAction,
                step => step,
            },
            _ => Step::WaitTurn,
        }
    }

    fn go_to_step(&mut self, step: Step) {
        self.fight.step = step.clone();
        self.fight.select = Select::default();
        self.fight.select.options = match step {
            Step::WaitingForStart => {
                let label = if self.fight.ready {
                    "Unready"
                } else {
                    "Ready up"
                };
                to_options(&[label])
            }
            Step::SelectAction => to_options(&ACTIONS),
            Step::SelectAttack => to_options(&ATTACKS),
            Step::SelectItem => match &self.data.inventory {
                Some(inventory) => inventory
                    .items
                    .iter()
                    .map(|item| SelectOption::new(&item.name, &item.name))
                    .collect(),
                None => vec![],
            },
            Step::SelectTarget => {
                self.select_target_team(Team::Blue);
                vec![]
            }
            Step::WaitTurn => vec![],
        };
    }

    pub fn handle_fight_key(&mut self, code: KeyCode) {
        match code {
            KeyCode::Enter => self.fight_enter(),
            KeyCode::Esc => self.fight_back(),
            KeyCode::Up => self.fight_move_cursor(-1),
            KeyCode::Down => self.fight_move_cursor(1),
            KeyCode::Left if self.fight.step == Step::SelectTarget => {
                self.select_target_team(Team::Red)
            }
            KeyCode::Right if self.fight.step == Step::SelectTarget => {
                self.select_target_team(Team::Blue)
            }
            _ => {}
        }
    }

    fn fight_enter(&mut self) {
        let choice = self
            .fight
            .select
            .options
            .get(self.fight.select.selected)
            .map(|option| option.value.clone());

        match self.fight.step {
            Step::WaitingForStart => self.fight_ready(),
            Step::SelectAction => match choice.as_deref() {
                Some("Attack") => self.go_to_step(Step::SelectAttack),
                Some("Items") => self.go_to_step(Step::SelectItem),
                Some("Flee") => self.fight_flee(),
                _ => {}
            },
            Step::SelectAttack => {
                if let Some(attack) = choice {
                    self.fight.action = Some(FightAction::Attack(attack));
                    self.go_to_step(Step::SelectTarget);
                }
            }
            Step::SelectItem => {
                if let Some(item) = choice {
                    self.fight.action = Some(FightAction::Item(item));
                    self.go_to_step(Step::SelectTarget);
                }
            }
            Step::SelectTarget => self.fight_confirm_target(),
            Step::WaitTurn => {}
        }
    }

    fn fight_back(&mut self) {
        match self.fight.step {
            Step::SelectAttack | Step::SelectItem => {
                self.go_to_step(Step::SelectAction)
            }
            Step::SelectTarget => match self.fight.action {
                Some(FightAction::Item(_)) => {
                    self.go_to_step(Step::SelectItem)
                }
                _ => self.go_to_step(Step::SelectAttack),
            },
            // TODO enlever ca pour eviter les missclick ?
            Step::WaitingForStart | Step::WaitTurn | Step::SelectAction => {
                self.exit()
            }
        }
    }

    fn fight_move_cursor(&mut self, delta: isize) {
        match self.fight.step {
            Step::SelectTarget => {
                let len = self.team_names(&self.fight.selected_team).len();
                self.fight.selected_option = self
                    .fight
                    .selected_option
                    .map(|index| move_cursor(index, delta, len));
            }
            Step::WaitTurn => {
                let logs = &mut self.fight.fight_logs;
                logs.scroll = if delta < 0 {
                    logs.scroll.saturating_add(1).min(logs.max_scroll())
                } else {
                    logs.scroll.saturating_sub(1)
                };
            }
            _ => {
                self.fight.select.selected = move_cursor(
                    self.fight.select.selected,
                    delta,
                    self.fight.select.options.len(),
                )
            }
        }
    }

    fn select_target_team(&mut self, team: Team) {
        let len = self.team_names(&team).len();
        self.fight.selected_option = if len == 0 {
            None
        } else {
            Some(self.fight.selected_option.unwrap_or(0).min(len - 1))
        };
        self.fight.selected_team = team;
    }

    pub fn team_names(&self, team: &Team) -> Vec<String> {
        let Some(fight) = &self.data.fight else {
            return vec![];
        };
        let entities = match team {
            Team::Red => &fight.red,
            Team::Blue => &fight.blue,
        };
        entities.iter().map(|entity| entity.name.clone()).collect()
    }

    fn fight_confirm_target(&mut self) {
        let Some(fight) = &self.data.fight else {
            self.fight_log("Error while accessing data.fight.");
            return;
        };
        let Some(fight_action) = &self.fight.action else {
            self.fight_log("Error while accessing fight_action.");
            return;
        };
        let Some(option) = self.fight.selected_option else {
            self.fight_log("Error while accessing selected_option.");
            return;
        };
        if let Some(target) = match self.fight.selected_team {
            Team::Blue => fight.blue.get(option).cloned(),
            Team::Red => fight.red.get(option).cloned(),
        } {
            let id = if target.npc_id.is_some() {
                target.npc_id.unwrap().to_string()
            } else {
                target.name.to_string()
            };
            self.fight_use_action(fight_action.clone(), id);
            self.go_to_step(Step::WaitTurn);
        }
    }

    fn fight_ready(&mut self) {
        self.fight.ready = !self.fight.ready;
        if self.fight.ready {
            match send_command_to_serv(
                &mut self.connection.writer,
                "ATTACK READY",
            ) {
                Ok(_) => return,
                Err(e) => self.fight_log(&e),
            }
        } else {
            match send_command_to_serv(
                &mut self.connection.writer,
                "ATTACK UNREADY",
            ) {
                Ok(_) => return,
                Err(e) => self.fight_log(&e),
            }
        }
        self.go_to_step(Step::WaitingForStart);
    }

    fn fight_flee(&mut self) {
        match send_command_to_serv(&mut self.connection.writer, "ATTACK FLEE")
        {
            Ok(_) => return,
            Err(e) => self.fight_log(&e),
        }
    }

    fn fight_use_action(&mut self, action: FightAction, target: String) {
        // TODO une fois le merge de jsam en place avec les items go faire des trucs avec action en plus. bref un truc plus pousse
        match send_command_to_serv(
            &mut self.connection.writer,
            &format!("ATTACK TARGET {}", target),
        ) {
            Ok(_) => return,
            Err(e) => self.fight_log(&e),
        }
    }
}
