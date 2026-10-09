// Messages envoyés par le client
pub enum ClientMessage {
    Connect(String),
    Look,
    Move { x: i32, y: i32 },
    Attack { target: String },
}

// Messages envoyés par le serveur
pub enum ServerMessage {
    Response(ServerResponse),
    Event(ServerEvent),
}

// Réponse du server liée a une commande client
pub enum ServerResponse {
    Connected,
    Look(LookResponse),
    Moved,
    AttackResult(AttackResult),
    Error(String),
}

// Événement qui peut être envoyé par le server
pub enum ServerEvent {
    PlayerJoined {
        name: String,
    },

    PlayerMoved {
        name: String,
        x: i32,
        y: i32,
    },

    PlayerLeft {
        name: String,
    },

    PlayerAttacked {
        attacker: String,
        target: String,
    },
}


// Données utilisées par les messages
pub struct LookResponse {
    pub players: Vec<PlayerInfo>,
    pub position: Position,
}

pub struct PlayerInfo {
    pub name: String,
    pub position: Position,
}

pub struct Position {
    pub x: i32,
    pub y: i32,
}

pub struct AttackResult {
    pub success: bool,
    pub damage: u32,
}

#[derive(Debug)]
pub enum ProtocolError {
    InvalidCommand,
    InvalidArguments,
    InvalidUtf8,
}