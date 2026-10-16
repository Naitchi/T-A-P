use crate::libs::timestamp;
use client::net::{init, send_command_to_serv, ServerListener};
use ratatui::DefaultTerminal;
use std::io::Result;
use std::net::TcpStream;
use std::sync::mpsc::Receiver;

#[derive(Debug, Default)]
pub struct App {
    pub writer: Option<TcpStream>,
    pub event_box: Option<Receiver<String>>,
    pub connected: bool,
    pub selected_option_menu: usize,
    pub scroll: u16,
    pub logs_height: u16,
    pub logs: Vec<String>,
    pub show_select: bool,
    pub select_title: String,
    pub selected_option: usize,
    pub select_options: Vec<String>,
    pub select_fn: Option<fn(&mut App, Vec<String>)>,
    pub title_input: String,
    pub show_input: bool,
    pub input: String,
    exit: bool,
}

impl ServerListener for App {
    fn event_box(&self) -> &Option<Receiver<String>> {
        return &self.event_box;
    }

    fn handle_server_line(&mut self, line: String) {
        self.log(&line);
    }
}

impl App {
    pub fn run(&mut self, terminal: &mut DefaultTerminal) -> Result<()> {
        while !self.exit {
            terminal.draw(|frame| self.draw(frame))?;
            if let Err(e) = &self.handle_all_server_lines() {
                self.log(e);
            }
            self.handle_events()?;
        }
        Ok(())
    }

    pub fn exit(&mut self) {
        if self.show_select || self.show_input {
            self.reset_select_options();
        } else {
            // TODO fermer proprement la connection au serveur
            self.exit = true;
        }
    }

    pub fn log(&mut self, message: &str) {
        // TODO limiter a 50 gl hf moi du futur
        self.logs.push(format!("[{}] {}", timestamp(), message));
        self.scroll = 0;
    }

    pub fn max_scroll(&self) -> u16 {
        (self.logs.len() as u16).saturating_sub(self.logs_height)
    }

    pub fn reset_select_options(&mut self) {
        self.select_title = "".to_string();
        self.selected_option = 0;
        self.select_options = [].to_vec();
        self.show_select = false;
        self.select_fn = None;
        self.input.clear();
        self.title_input.clear();
        self.show_input = false;
    }

    pub fn fn_talk(&mut self, name: Vec<String>) {
        // TODO recupere les donnees du monde (soit qu'on a deja soit on demande au serveur)
        // Pour l'instant utilisation de donnees en dur
        let pnj = ["test".to_string()];

        if !name.is_empty() {
            // TODO recupere les donnees du monde (soit qu'on a deja soit on demande au serveur)
            self.log(&format!("{}: Hello Wanderer and the world.", name[0]));
        } else if !pnj.is_empty() {
            self.show_select = true;
            self.select_options = pnj.to_vec();
            self.select_fn = Some(App::fn_talk);
            self.select_title = "the PNJ you want to talk to: ".to_string();
        } else {
            self.log("No PNJ to talk to.");
        }
    }

    pub fn fn_move(&mut self, direction: Vec<String>) {
        // TODO recupere les donnees du monde (soit qu'on a deja soit on demande au serveur)
        // Pour l'instant utilisation de donnees en dur
        let directions = [
            "north".to_string(),
            "east".to_string(),
            "south".to_string(),
            "west".to_string(),
        ];

        if !direction.is_empty() {
            // TODO faire la demande au serveur pour pouvoir bouger dans cette direction et si tout s'est bien passe on affiche le message
            self.log(&format!(
                "MOVE: You walk to the {} and arrive into a new room.",
                direction[0]
            ));
        } else if !directions.is_empty() {
            self.show_select = true;
            self.select_options = directions.to_vec();
            self.select_fn = Some(App::fn_move);
            self.select_title = "the direction you want to head to: ".to_string();
        } else {
            self.log("MOVE: There is no escape. You are trapped.");
        }
    }

    pub fn fn_chat(&mut self, args: Vec<String>) {
        let scopes = [
            "GLOBAL".to_string(),
            "ROOM".to_string(),
            "GROUP".to_string(),
            "PRIVATE".to_string(),
        ];

        if !args.is_empty() {
            if args.len() > 1 {
                // TODO faire la demande au serveur pour pouvoir bouger dans cette direction et si tout s'est bien passe on affiche le message
                self.log(&format!("[{}] Username: {}", args[0], args[1]));
            } else {
                self.show_input = true;
                self.title_input = " Enter your message: ".to_string();
                self.show_select = false;
            }
        } else {
            self.show_select = true;
            self.select_options = scopes.to_vec();
            self.select_fn = Some(App::fn_chat);
            self.select_title = "the scope to chat with: ".to_string();
        }
    }

    pub fn fn_take(&mut self, item: Vec<String>) {
        // TODO recupere les donnees du monde (soit qu'on a deja soit on demande au serveur)
        // Pour l'instant utilisation de donnees en dur
        let items = [
            "sword".to_string(),
            "stick".to_string(),
            "scroll".to_string(),
            "potion".to_string(),
            "A Strange Idol".to_string(),
        ];

        if !item.is_empty() {
            // TODO recupere les donnees du monde (soit qu'on a deja soit on demande au serveur)
            self.log(&format!("Take: You took {}.", item[0]));
        } else if !items.is_empty() {
            self.show_select = true;
            self.select_options = items.to_vec();
            self.select_fn = Some(App::fn_take);
            self.select_title = "the item you want to take: ".to_string();
        } else {
            self.log("No Items laying around.");
        }
    }

    pub fn fn_look(&mut self) {
        match send_command_to_serv(&mut self.writer, "LOOK") {
            Ok(_) => return,
            Err(e) => self.log(&e),
        }
    }

    pub fn fn_quest(&mut self, name: Vec<String>) {
        // TODO recupere les donnees du monde (soit qu'on a deja soit on demande au serveur)
        // Pour l'instant utilisation de donnees en dur
        let pnj = ["test".to_string()];

        if !name.is_empty() {
            // TODO recupere les donnees du monde (soit qu'on a deja soit on demande au serveur)
            self.log(&format!("{}: I need you to kill X skeleton", name[0]));
        } else if !pnj.is_empty() {
            self.show_select = true;
            self.select_options = pnj.to_vec();
            self.select_fn = Some(App::fn_talk);
            self.select_title = "the PNJ you want to talk to: ".to_string();
        } else {
            self.log("No PNJ to talk to.");
        }
    }

    pub fn fn_who(&mut self) {
        // TODO recupere les donnees du monde (soit qu'on a deja soit on demande au serveur) et les traites pour avoir un affichage cool
        // Pour l'instant utilisation de donnees en dur
        let players_nb = 5;

        self.log(&format!(
            "WHO: You look around you and see {} players.",
            players_nb,
        ));
    }

    pub fn fn_connect(&mut self, username: String) {
        if !self.connected {
            if username.is_empty() {
                self.show_input = true;
                self.title_input = " Enter your Username: ".to_string()
            } else {
                // TODO lie ca a un .env pour facilite la modification par un utilisateur
                match init("0.0.0.0:4242") {
                    Ok((writer, event_box)) => {
                        self.writer = Some(writer);
                        self.event_box = Some(event_box);
                    }
                    Err(message) => self.log(&message),
                }
                if let Err(e) =
                    send_command_to_serv(&mut self.writer, &format!("CONNECT {}", self.input))
                {
                    self.log(&e);
                    return;
                }
                self.connected = true; // TODO pour l'instant je le mets la mais apres il faudra traiter les events et si on voit le OK hello proto=1 on le passe a true
                self.reset_select_options();
            }
        }
    }
}
