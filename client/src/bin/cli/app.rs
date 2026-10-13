use crate::libs::timestamp;
use ratatui::DefaultTerminal;
use std::io::Result;

#[derive(Debug, Default)]
pub struct App {
    pub selected_option_menu: usize,
    pub scroll: u16,
    pub logs_height: u16,
    pub logs: Vec<String>,
    pub show_select: bool,
    pub select_title: String,
    pub selected_option: usize,
    pub select_options: Vec<String>,
    exit: bool,
}

impl App {
    pub fn run(&mut self, terminal: &mut DefaultTerminal) -> Result<()> {
        while !self.exit {
            terminal.draw(|frame| self.draw(frame))?;
            self.handle_events()?;
        }
        Ok(())
    }

    pub fn exit(&mut self) {
        if self.show_select {
            self.reset_select_options();
        } else {
            self.exit = true;
        }
    }

    pub fn log(&mut self, message: &str) {
        self.logs.push(format!("[{}] {}", timestamp(), message));
    }

    pub fn max_scroll(&self) -> u16 {
        (self.logs.len() as u16).saturating_sub(self.logs_height)
    }

    pub fn reset_select_options(&mut self) {
        self.select_title = "".to_string();
        self.selected_option = 0;
        self.select_options = [].to_vec();
        self.show_select = false;
    }

    pub fn fn_talk(&mut self, name: String) {
        // TODO recupere les donnees du monde (soit qu'on a deja soit on demande au serveur)
        // Pour l'instant utilisation de donnees en dur
        let pnj = [
            "test".to_string(),
            "test1".to_string(),
            "test2".to_string(),
            "test".to_string(),
            "test1".to_string(),
            "test2".to_string(),
            "test".to_string(),
            "test1".to_string(),
            "test2".to_string(),
            "test".to_string(),
            "test1".to_string(),
            "test2".to_string(),
            "test".to_string(),
            "test1".to_string(),
            "test2".to_string(),
            "test".to_string(),
            "test1".to_string(),
            "test2".to_string(),
            "test".to_string(),
            "test1".to_string(),
            "test2".to_string(),
            "test".to_string(),
            "test1".to_string(),
            "test2".to_string(),
            "test".to_string(),
            "test1".to_string(),
            "test2".to_string(),
            "test".to_string(),
            "test1".to_string(),
            "test2".to_string(),
        ];

        if name.len() > 0 {
            // TODO recupere les donnees du monde (soit qu'on a deja soit on demande au serveur)
            self.log(&format!("{}: Hello Wanderer and the world.", name))
        } else if pnj.len() > 1 {
            self.show_select = true;
            self.select_options = pnj.to_vec();
            // TODO voir pour changer le nom
            self.select_title = "the PNJ you want to talk to: ".to_string();
        } else if pnj.len() == 1 {
            // TODO recupere les donnees du monde (soit qu'on a deja soit on demande au serveur)
            self.log("NAME: Hello Wanderer and the world.")
        } else {
            self.log("No PNJ to talk to.")
        }
    }
}
