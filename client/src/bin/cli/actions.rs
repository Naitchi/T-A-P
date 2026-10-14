use crate::app::App;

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
        let action: &Actions = &Actions::ALL[self.selected_option_menu];
        match action {
            Actions::Quit => self.exit(),
            Actions::Talk => self.fn_talk(vec![]),
            Actions::Look => self.fn_look(),
            Actions::Move => self.fn_move(vec![]),
            Actions::Chat => self.fn_chat(vec![]),
            Actions::Take => self.fn_take(vec![]),
            Actions::Who => self.fn_who(),
            Actions::Quest => self.fn_quest(vec![]),
            Actions::Inventory // TODO DROP dans inventory
            | Actions::Attack
            | Actions::Status
            | Actions::Quests
            | Actions::Group => self.log(&format!(
                "{}: No action defined for this option",
                action.label()
            )),
        }
    }
}
