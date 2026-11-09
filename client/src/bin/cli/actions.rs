use crate::app::App;
use client::net::{init, send_command_to_serv};
use shared::protocol::ItemView;

#[derive(Debug, Clone)]
pub enum Actions {
    Look,
    Move,
    Chat,
    Take,
    Inventory,
    Talk,
    Attack,
    Status,
    Quest,
    Quests,
    Who,
    Group,
    Quit,
}

impl Actions {
    pub const ALL: [Actions; 13] = [
        Actions::Look,
        Actions::Move,
        Actions::Chat,
        Actions::Take,
        Actions::Inventory,
        Actions::Talk,
        Actions::Attack,
        Actions::Status,
        Actions::Quest,
        Actions::Quests,
        Actions::Who,
        Actions::Group,
        Actions::Quit,
    ];

    pub fn label(&self) -> &'static str {
        match self {
            Actions::Look => "Look",
            Actions::Move => "Move",
            Actions::Chat => "Chat",
            Actions::Take => "Take",
            Actions::Inventory => "Inventory",
            Actions::Talk => "Talk",
            Actions::Attack => "Attack",
            Actions::Status => "Status",
            Actions::Quest => "Quest",
            Actions::Quests => "Quests",
            Actions::Who => "Who",
            Actions::Group => "Group",
            Actions::Quit => "Quit",
        }
    }
}

// TODO il faut que je change tout pour qu'il y ai plus de tableau de merde en vrai juste des args en options

impl App {
    pub fn select_option(&mut self) {
        let action: &Actions = &Actions::ALL[self.menu_selected];
        match action {
            Actions::Quit => self.exit(),
            Actions::Talk => self.fn_talk(vec![]),
            Actions::Look => self.fn_look(),
            Actions::Move => self.fn_move(vec![]),
            Actions::Chat => self.fn_chat(vec![]),
            Actions::Take => self.fn_take(vec![]),
            Actions::Who => self.fn_who(),
            Actions::Quest => self.fn_quest(vec![]),
            Actions::Inventory => self.fn_inventory(vec![]), // TODO faire un menu sinde en deux horizontalement, gauche les trucs sur ton equipement a la fallout et a droite la listes de tes items quand on clique sur un item on a le choix entre le desequiper si il est sur nous ou l'equiper , ou de le DROP
            Actions::Group => self.fn_group(vec![]),
            Actions::Status => self.fn_status(),
            Actions::Attack => self.fn_attack(vec![]),
            Actions::Quests => self.fn_quests(),
        }
    }

    pub fn fn_attack(&mut self, ennemie: Vec<String>) {
        // TODO voir dans le serveur si ils peuvent se target eux meme
        // TODO juste faire pour qu'on puisse attaquer un joueur dans le back enfaite IKEK
        let possible_ennemies: Vec<String> = // TODO il faudrait enlever le nom du joueur de la list sinon il va essayer de s'attacker lui meme
            if let Some(room) = &self.data.room {
                let mut ennemies: Vec<String> = room.npcs.iter().map(|npc| npc.name.clone()).collect();
                ennemies.extend(
                    room.players_coord
                        .iter()
                        .map(|(name, _)| name.clone())
                );
                ennemies
            } else {
                vec![]
            };

        // TODO j'affiche directe la liste d'ennemie faire une verif si y'a deja un fight et si y'en a un lui laisser l'option de join ou d'attacker ?
        if !ennemie.is_empty() {
            if let Err(e) = send_command_to_serv(
                &mut self.connection.writer,
                &format!("ATTACK {}", ennemie[0]),
            ) {
                self.log(&e);
            }
            self.reset_select_options();
        } else if !possible_ennemies.is_empty() {
            self.select.show = true;
            self.select.options = possible_ennemies;
            self.select.callback = Some(App::fn_attack);
            self.select.title = "the personn you want to attack: ".to_string();
        } else {
            self.log("No one to attack.");
        }
        // TODO mnt je dois mettre attack en OK et envoye une update a tout les joueurs.
        // TODO faire une mok pour quand il clique sur attaque je suis sense lui montrer tout les gens sur la map mais pour l'instant je stock pas donc useless.
        // TODO afficher un Select si il veut join ou attacker
        // soit un input soit une selection de gens/npc dans la salle.
        // Ensuite on affiche le fight comme sur le draw.io.
    }

    pub fn fn_group(&mut self, args: Vec<String>) {
        let options = [
            "CREATE".to_string(),
            "INVITE".to_string(),
            "JOIN".to_string(),
            "LEAVE".to_string(),
        ];

        if args.is_empty() {
            self.select.show = true;
            self.select.options = options.to_vec();
            self.select.callback = Some(App::fn_group);
            self.select.title = "the option you want to use: ".to_string();
        } else if args.len() == 1 {
            match args[0].as_str() {
                "CREATE" | "LEAVE" => {
                    if let Err(e) = send_command_to_serv(
                        &mut self.connection.writer,
                        &format!("GROUP {}", args[0]),
                    ) {
                        self.log(&e);
                    }
                    self.reset_select_options();
                }
                "INVITE" => {
                    self.input.show = true;
                    self.input.title =
                        " Enter the user you want to invite: ".to_string();
                    self.select.show = false;
                }
                "JOIN" => {
                    self.input.show = true;
                    self.input.title =
                        " Enter the group name you want to join: ".to_string();
                    self.select.show = false;
                }
                _ => self.log("Error invalid option for GROUP."),
            }
        } else {
            if let Err(e) = send_command_to_serv(
                &mut self.connection.writer,
                &format!("GROUP {} {}", args[0], args[1]),
            ) {
                self.log(&e);
            }
            self.reset_select_options();
        }
    }

    pub fn fn_inventory(&mut self, item: Vec<String>) {
        // TODO il faudrait que quand je traite les donnees je les mets dans le select.
        if !self.select.show && item.is_empty() {
            if let Err(e) =
                send_command_to_serv(&mut self.connection.writer, "INVENTORY")
            {
                self.log(&e);
            }
            self.select.callback = Some(App::fn_inventory);
            self.select.show = true;
            self.select.title = "an equipement piece:".to_string();
            self.select.options =
                vec!["Daguer".to_string(), "Shield".to_string()];
        } else if !item.is_empty() {
            self.popup.title = format!("{}", item[0]);
            // TODO faire une condition si c'est equiper ou non, faudrait que je vois la struct des objets etc. (pour l'instant je garde comme ca.)
            self.popup.options = vec![
                ("Equip".to_string(), App::fn_equip),
                ("Drop".to_string(), App::fn_drop),
            ];
        } else {
            self.reset_select_options();
        }
    }

    pub fn fn_drop(&mut self, items: Vec<String>) {
        if !items.is_empty() {
            match send_command_to_serv(
                &mut self.connection.writer,
                &format!("DROP {}", items[0]),
            ) {
                Ok(_) => return,
                Err(e) => self.log(&e),
            }
        }
    }

    pub fn fn_equip(&mut self, items: Vec<String>) {
        if !items.is_empty() {
            self.log(&format!("{} has been equiped.", items[0]));
        }

        // TODO pour l'instant elle doit pas exister dans le serveur donc je la commente et je renvoie juste un log
        // if !items.is_empty(){
        //     match send_command_to_serv(&mut self.connection.writer, &format!("EQUIP {}", items[0])) {
        //         Ok(_) => return,
        //         Err(e) => self.log(&e),
        //     }
        // }
    }

    pub fn fn_talk(&mut self, name: Vec<String>) {
        let npcs: Vec<String> = if let Some(room) = &self.data.room {
            room.npcs.iter().map(|npc| npc.name.clone()).collect()
        } else {
            vec![]
        };

        if !name.is_empty() {
            if let Err(e) = send_command_to_serv(
                &mut self.connection.writer,
                &format!("TALK {}", name[0]),
            ) {
                self.log(&e);
            }
            self.reset_select_options();
        } else if !npcs.is_empty() {
            self.select.show = true;
            self.select.options = npcs;
            self.select.callback = Some(App::fn_talk);
            self.select.title = "the NPC you want to talk to: ".to_string();
        } else {
            self.log("No NPC to talk to.");
        }
    }

    pub fn fn_move(&mut self, direction: Vec<String>) {
        let directions: Vec<String> = if let Some(room) = &self.data.room {
            room.exits.keys().cloned().collect()
        } else {
            vec![]
        };

        if !direction.is_empty() {
            if let Err(e) = send_command_to_serv(
                &mut self.connection.writer,
                &format!("MOVE {}", direction[0]),
            ) {
                self.log(&e);
            }
            self.reset_select_options();
        } else if !directions.is_empty() {
            self.select.show = true;
            self.select.options = directions.to_vec();
            self.select.callback = Some(App::fn_move);
            self.select.title =
                "the direction you want to head to: ".to_string();
        } else {
            self.log("MOVE: There is no escape. You are trapped.");
        }
    }

    pub fn fn_chat(&mut self, args: Vec<String>) {
        let scopes = [
            "GLOBAL".to_string(),
            "ROOM".to_string(),
            "GROUP".to_string(),
            "PRIVATE".to_string(), // TODO pas encore code dans le back
        ];

        if !args.is_empty() {
            if args.len() > 1 {
                if let Err(e) = send_command_to_serv(
                    &mut self.connection.writer,
                    &format!("CHAT {} {}", args[0], args[1]),
                ) {
                    self.log(&e);
                }
                self.reset_select_options();
            } else {
                self.input.show = true;
                self.input.title = " Enter your message: ".to_string();
                self.select.show = false;
            }
        } else {
            self.select.show = true;
            self.select.options = scopes.to_vec();
            self.select.callback = Some(App::fn_chat);
            self.select.title = "the scope to chat with: ".to_string();
        }
    }

    pub fn fn_take(&mut self, item: Vec<String>) {
        let items: Vec<ItemView> = if let Some(room) = &self.data.room {
            room.items.clone()
        } else {
            vec![]
        };

        if !item.is_empty() {
            match items.iter().find(|i| i.name == item[0]) {
                Some(i) => {
                    if let Err(e) = send_command_to_serv(
                        &mut self.connection.writer,
                        &format!("TAKE {}", i.id),
                    ) {
                        self.log(&e);
                    }
                }
                None => self.log(
                    "Error while getting the item, maybe someone took it!",
                ),
            }
            self.reset_select_options();
        } else if !items.is_empty() {
            self.select.show = true;
            self.select.options =
                items.iter().map(|item| item.name.to_string()).collect();
            self.select.callback = Some(App::fn_take);
            self.select.title = "the item you want to take: ".to_string();
        } else {
            self.log("No Items laying around.");
        }
    }

    pub fn fn_look(&mut self) {
        match send_command_to_serv(&mut self.connection.writer, "LOOK") {
            Ok(_) => return,
            Err(e) => self.log(&e),
        }
    }

    pub fn fn_quest(&mut self, name: Vec<String>) {
        if let Some(room) = &self.data.room {
            let npc: Vec<String> =
                room.npcs.iter().map(|npc| npc.name.clone()).collect();

            if !name.is_empty() {
                match send_command_to_serv(
                    &mut self.connection.writer,
                    &format!("QUEST {}", name[0]),
                ) {
                    Ok(_) => return,
                    Err(e) => self.log(&e),
                }
            } else if !npc.is_empty() {
                self.select.show = true;
                self.select.options = npc.to_vec();
                self.select.callback = Some(App::fn_quest);
                self.select.title =
                    "the NPC you want to talk to: ".to_string();
            } else {
                self.log("No NPC to talk to.");
            }
        };
    }

    pub fn fn_quests(&mut self) {
        match send_command_to_serv(&mut self.connection.writer, "QUESTS") {
            Ok(_) => return,
            Err(e) => self.log(&e),
        }
    }

    pub fn fn_who(&mut self) {
        match send_command_to_serv(&mut self.connection.writer, "WHO") {
            Ok(_) => return,
            Err(e) => self.log(&e),
        }
    }

    pub fn fn_status(&mut self) {
        match send_command_to_serv(&mut self.connection.writer, "STATUS") {
            Ok(_) => return,
            Err(e) => self.log(&e),
        }
    }

    pub fn fn_connect(&mut self, username: String) {
        if !self.connection.connected {
            if username.is_empty() {
                self.input.show = true;
                self.input.title = " Enter your Username: ".to_string()
            } else {
                // TODO lie ca a un .env pour facilite la modification par un utilisateur
                match init("0.0.0.0:4242") {
                    Ok((writer, event_box)) => {
                        self.connection.writer = Some(writer);
                        self.connection.event_box = Some(event_box);
                    }
                    Err(message) => self.log(&message),
                }
                self.connection.username = username;
                if let Err(e) = send_command_to_serv(
                    &mut self.connection.writer,
                    &format!("CONNECT {}", self.input.value),
                ) {
                    self.log(&e);
                    return;
                }
                self.reset_select_options();
            }
        }
    }
}
