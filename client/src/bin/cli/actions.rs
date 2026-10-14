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
            Actions::Inventory // TODO faire un menu sinde en deux horizontalement, gauche les trucs sur ton equipement a la fallout et a droite la listes de tes items quand on clique sur un item on a le choix entre le desequiper si il est sur nous ou l'equiper , ou de le DROP
            | Actions::Attack // TODO une liste de choix de qui attaquer puis tour par tour tu en mode pokemon.
            | Actions::Status // TODO un petit menu en mode avec des barres colore pour donner le status du joueur
            | Actions::Quests // Faire un truc comme logs mais avec des quests dans des ascii de parchemins ?
            | Actions::Group => self.log(&format!( // TODO faure toutes les fonctions de merde ou personnes en a rien a branler des groupes de con :)
                "{}: No action defined for this option",
                action.label()
            )),
        }
    }
}
