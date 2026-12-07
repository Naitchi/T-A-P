use crate::app::{to_options, App, SelectOption};
use client::net::{init, send_command_to_serv};
use shared::entity_state::EntityState;
use shared::protocol::{ItemTypeView, ItemView};

const INVENTORY_TITLE: &str = "the item you want to use: ";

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

impl App {
    pub fn select_option(&mut self) {
        let action: &Actions = &Actions::ALL[self.menu_selected];
        match action {
            Actions::Quit => self.quit(),
            Actions::Talk => self.fn_talk(vec![]),
            Actions::Look => self.fn_look(),
            Actions::Move => self.fn_move(vec![]),
            Actions::Chat => self.fn_chat(vec![]),
            Actions::Take => self.fn_take(vec![]),
            Actions::Who => self.fn_who(),
            Actions::Quest => self.fn_quest(vec![]),
            Actions::Inventory => self.fn_inventory(vec![]),
            Actions::Group => self.fn_group(vec![]),
            Actions::Status => self.fn_status(),
            Actions::Attack => self.fn_attack(vec![]),
            Actions::Quests => self.fn_quests(),
        }
    }

    pub fn fn_attack(&mut self, args: Vec<String>) {
        let Some(room) = self.data.room.clone() else {
            self.log("Error while fetching room: No room.");
            self.reset_select_options();
            return;
        };
        let ennemies = npc_options(&room.npcs);
        let joinable: Vec<SelectOption> = room
            .players_in_fight
            .iter()
            .filter(|name| **name != self.connection.username)
            .map(|name| SelectOption::new(name, &format!("JOIN {}", name)))
            .collect();

        match args.first().map(String::as_str) {
            None if !joinable.is_empty() => self.open_attack_select(
                "what you want to do: ",
                to_options(&["Attack", "Join"]),
            ),
            None | Some("Attack") if ennemies.is_empty() => {
                self.log("No one to attack.");
                self.reset_select_options();
            }
            None | Some("Attack") => self.open_attack_select(
                "the personn you want to attack: ",
                ennemies,
            ),
            Some("Join") if joinable.is_empty() => {
                self.log("No fight to join.");
                self.reset_select_options();
            }
            Some("Join") => self.open_attack_select(
                "the player whose fight you want to join: ",
                joinable,
            ),
            Some(target) => {
                if let Err(e) = send_command_to_serv(
                    &mut self.connection.writer,
                    &format!("ATTACK {}", target),
                ) {
                    self.log(&e);
                }
                self.reset_select_options();
            }
        }
    }

    fn open_attack_select(&mut self, title: &str, options: Vec<SelectOption>) {
        self.select.show = true;
        self.select.selected = 0;
        self.select.options = options;
        self.select.callback = Some(App::fn_attack);
        self.select.title = title.to_string();
    }

    pub fn fn_group(&mut self, args: Vec<String>) {
        let options = to_options(&["CREATE", "INVITE", "JOIN", "LEAVE"]);

        if args.is_empty() {
            self.select.show = true;
            self.select.options = options;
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
        if !self.select.show && item.is_empty() {
            self.request_inventory();
        } else if let Some(item_id) = item.first() {
            let Some(item) = self.inventory_item(item_id) else {
                return;
            };
            self.popup.title = item.name.clone();
            self.popup.description =
                Some(item.description.clone()).filter(|text| !text.is_empty());
            self.popup.options = match &item.item_type {
                ItemTypeView::Equipement(equipement) if equipement.equiped => {
                    vec![("Unequip".to_string(), App::fn_use_item)]
                }
                ItemTypeView::Equipement(_) => vec![
                    ("Equip".to_string(), App::fn_use_item),
                    ("Drop".to_string(), App::fn_drop),
                ],
                ItemTypeView::Consumable(_) => vec![
                    ("Use".to_string(), App::fn_use_item),
                    ("Drop".to_string(), App::fn_drop),
                ],
                _ => vec![("Drop".to_string(), App::fn_drop)],
            };
        } else {
            self.reset_select_options();
        }
    }

    pub fn open_inventory(&mut self) {
        let options = self.inventory_options();
        if options.is_empty() {
            self.log("Your inventory is empty.");
            return;
        }
        self.select.show = true;
        self.select.callback = Some(App::fn_inventory);
        self.select.title = INVENTORY_TITLE.to_string();
        self.select.options = options;
        self.select.selected = 0;
    }

    pub fn refresh_inventory(&mut self) {
        if !self.select.show
            || self.select.title != INVENTORY_TITLE
            || !self.popup.options.is_empty()
        {
            return;
        }
        let options = self.inventory_options();
        if options.is_empty() {
            self.reset_select_options();
            self.log("Your inventory is empty.");
            return;
        }
        self.select.selected = self.select.selected.min(options.len() - 1);
        self.select.options = options;
    }

    fn request_inventory(&mut self) {
        if let Err(e) =
            send_command_to_serv(&mut self.connection.writer, "INVENTORY")
        {
            self.log(&e);
        }
    }

    fn inventory_options(&self) -> Vec<SelectOption> {
        match &self.data.inventory {
            Some(inventory) => inventory
                .items
                .iter()
                .map(|item| {
                    SelectOption::new(
                        &item_label(item),
                        String::from(item.id).as_str(),
                    )
                })
                .collect(),
            None => vec![],
        }
    }

    fn inventory_item(&self, item_id: &str) -> Option<ItemView> {
        self.data
            .inventory
            .as_ref()?
            .items
            .iter()
            .find(|item| String::from(item.id).as_str() == item_id)
            .cloned()
    }

    pub fn fn_drop(&mut self, items: Vec<String>) {
        if let Some(item_id) = items.first() {
            match send_command_to_serv(
                &mut self.connection.writer,
                &format!("DROP {}", item_id),
            ) {
                Ok(_) => self.request_inventory(),
                Err(e) => self.log(&e),
            }
        }
    }

    pub fn use_command(&self, item_id: &str, target: &str) -> String {
        let kind =
            match self.inventory_item(item_id).map(|item| item.item_type) {
                Some(ItemTypeView::Equipement(_)) => "EQUIP",
                _ => "CONSUM",
            };
        format!("USE {} {} {}", kind, item_id, target)
    }

    pub fn fn_use_item(&mut self, items: Vec<String>) {
        if let Some(item_id) = items.first() {
            let command = self.use_command(item_id, &self.connection.username);
            match send_command_to_serv(&mut self.connection.writer, &command) {
                Ok(_) => self.request_inventory(),
                Err(e) => self.log(&e),
            }
        }
    }

    pub fn fn_talk(&mut self, npc_id: Vec<String>) {
        let npcs: Vec<SelectOption> = if let Some(room) = &self.data.room {
            npc_options(&room.npcs)
        } else {
            vec![]
        };

        if !npc_id.is_empty() {
            if let Err(e) = send_command_to_serv(
                &mut self.connection.writer,
                &format!("TALK {}", npc_id[0]),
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
        let directions: Vec<SelectOption> = if let Some(room) = &self.data.room
        {
            room.exits
                .keys()
                .map(|direction| SelectOption::new(direction, direction))
                .collect()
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
        let scopes = to_options(&["GLOBAL", "ROOM", "GROUP"]);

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
            self.select.options = scopes;
            self.select.callback = Some(App::fn_chat);
            self.select.title = "the scope to chat with: ".to_string();
        }
    }

    pub fn fn_take(&mut self, item_id: Vec<String>) {
        let items: Vec<SelectOption> = if let Some(room) = &self.data.room {
            room.items
                .iter()
                .map(|item| {
                    SelectOption::new(
                        &item.name,
                        String::from(item.id).as_str(),
                    )
                })
                .collect()
        } else {
            vec![]
        };

        if !item_id.is_empty() {
            if let Err(e) = send_command_to_serv(
                &mut self.connection.writer,
                &format!("TAKE {}", item_id[0]),
            ) {
                self.log(&e);
            }
            self.reset_select_options();
        } else if !items.is_empty() {
            self.select.show = true;
            self.select.options = items;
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

    pub fn fn_quest(&mut self, npc_id: Vec<String>) {
        if let Some(room) = &self.data.room {
            let npc: Vec<SelectOption> = npc_options(&room.npcs);

            if !npc_id.is_empty() {
                match send_command_to_serv(
                    &mut self.connection.writer,
                    &format!("QUEST {}", npc_id[0]),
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

pub fn item_label(item: &ItemView) -> String {
    match &item.item_type {
        ItemTypeView::Equipement(equipement) if equipement.equiped => {
            format!("{} (equipped)", item.name)
        }
        ItemTypeView::Consumable(consumable) => {
            format!("{} (x{})", item.name, consumable.amont)
        }
        _ => item.name.clone(),
    }
}

fn npc_options(npcs: &[EntityState]) -> Vec<SelectOption> {
    npcs.iter()
        .filter(|npc| !npc.is_fighting)
        .map(|npc| SelectOption::new(&npc.name, String::from(npc.id).as_str()))
        .collect()
}
