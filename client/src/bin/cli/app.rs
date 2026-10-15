use crate::libs::timestamp;
use ratatui::DefaultTerminal;
use std::io::Result;
use std::io::{self, Read, Write};
use std::net::TcpStream;

#[derive(Debug, Default)]
pub struct App {
    pub stream: Option<TcpStream>,
    pub connected: bool, // TODO changer ca et stocker le thread ou un truc du style idk encore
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

impl App {
    pub fn run(&mut self, terminal: &mut DefaultTerminal) -> Result<()> {
        while !self.exit {
            terminal.draw(|frame| self.draw(frame))?;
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
            self.select_fn = Some(App::fn_talk);
            self.select_title = "the PNJ you want to talk to: ".to_string();
        } else {
            self.log("No Items laying around.");
        }
    }

    pub fn fn_look(&mut self) {
        let Some(stream) = self.stream.as_mut() else {
            return;
        };

        if let Err(e) = stream.write_all(b"LOOK\n") {
            self.log(&format!("Error sending LOOK: {e}"));
            return;
        }

        // TODO: récupérer les données du monde et les traiter.
        self.log(
            "LOOK: You look around you and see only colorless void. \
            No warmth, no cold, only void.",
        );
    }
    // pub fn fn_look(&mut self) {
    //     let Some(stream)  = self.stream else {
    //         return
    //     };
    //     stream.write("LOOK".as_bytes());
    //     // TODO recupere les donnees du monde (soit qu'on a deja soit on demande au serveur) et les traites pour avoir un affichage cool
    //     // Pour l'instant utilisation de donnees en dur
    //     self.log(
    //         "LOOK: You look around you and see only colorless void. No warmth, no cold only. Void.",
    //     );
    // }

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

    pub fn fn_connect(&mut self, message: String) {
        if !self.connected {
            if message.is_empty() {
                self.show_input = true;
                self.title_input = " Enter your Username: ".to_string()
            } else {
                // TODO adresse en dur la remplacer par une variable .env pour facilite la modification
                match TcpStream::connect("0.0.0.0:4242") {
                    Ok(stream) => self.stream = Some(stream),
                    Err(error) => {
                        self.log(&format!("Connection error: {error}."));
                    }
                }

                // if self.stream { TODO faire une securite pour le unwrap (ca me clc pour le moment)
                match self.stream.as_ref().unwrap().try_clone() {
                    Ok(mut stream) => {
                        let _ = stream.write_all(&format!("CONNECT {}", self.input).as_bytes());
                    }

                    Err(error) => self.log(&format!("Connection error: {}.", error)),
                }
                // }

                self.connected = true;
                self.log(&format!("You are connected to the server {}!", message));
                // TODO ou push un message dans le log en mode impossible de se connecter avec ce pseudo whatever
                self.reset_select_options();
            }
        }
    }
}
