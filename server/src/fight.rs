pub struct Fight {
    team_one: Vec<String>,
    team_two: Vec<String>,
}

impl Fight {
    pub fn new_fight() -> Fight {
        Fight {
            team_one: Vec::new(),
            team_two: Vec::new(),
        }
    }

    pub fn add_in_team(&mut self, player_name: String, team_id: usize) {
        match team_id {
            1 => self.team_one.push(player_name),
            2 => self.team_two.push(player_name),
            _ => {}
        }
    }

    pub fn get_team(&self, team_id: usize) -> Vec<String> {
        match team_id {
            1 => self.team_one.clone(),
            2 => self.team_two.clone(),
            _ => {
                let mut combined: Vec<String> = vec![];
                combined.extend(self.team_one.clone());
                combined.extend(self.team_two.clone());
                combined
            }
        }
    }
}
