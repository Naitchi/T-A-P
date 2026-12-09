#[derive(Debug)]
pub enum ProtocolError {
    // Err response needed from the protocol
    NameInUse,
    NoExit,
    NotInGroup,
    AlreadyInGroup,
    ItemNotFound,
    ItemNotInInventory,
    ItemNotUsable,
    ItemInUse,
    NpcNotFound,
    NpcNotHostile,
    NoQuestAvailable,
    ConnectionFailed,
    SendFailed,
    // Custom err response for the protocol
    AlreadyConnected,
    NotConnected,
    InvalidCommand,
    InvalidArguments,
    InvalidUtf8,
    LineTooLong,
    NotInvited,
    PlayerNotFound,
    GroupNotFound,
    NotInFight,
    TargetNotInFight,
    TargetNotFound,
    InvalidTarget,
    AlreadyInFight,
    NpcAlreadyInFight,
    NotYourTurn,
    FightAlreadyStarted,
    FightNotStarted,
    NpcNotOpponent,
    LocationNotFound,
    InternalError(String),
}

impl ProtocolError {
    // Internal error we print the error in the logs, clients get ERR 902
    pub fn internal(detail: &str) -> ProtocolError {
        ProtocolError::InternalError(detail.to_string())
    }

    pub fn to_response(&self) -> &'static str {
        match self {
            ProtocolError::NameInUse => "ERR 201 NAME_IN_USE",
            ProtocolError::NoExit => "ERR 301 NO_EXIT",
            ProtocolError::NotInGroup => "ERR 401 NOT_IN_GROUP",
            ProtocolError::AlreadyInGroup => "ERR 402 ALREADY_IN_GROUP",
            ProtocolError::ItemNotFound => "ERR 404 ITEM_NOT_FOUND",
            ProtocolError::ItemNotInInventory => {
                "ERR 404 ITEM_NOT_IN_INVENTORY"
            }
            ProtocolError::NpcNotFound => "ERR 404 NPC_NOT_FOUND",
            ProtocolError::NpcNotHostile => "ERR 405 NPC_NOT_HOSTILE",
            ProtocolError::NoQuestAvailable => "ERR 406 NO_QUEST_AVAILABLE",
            ProtocolError::ConnectionFailed => "ERR 900 CONNECTION_FAILED",
            ProtocolError::SendFailed => "ERR 901 SEND_FAILED",
            ProtocolError::AlreadyConnected => "ERR 202 ALREADY_CONNECTED",
            ProtocolError::NotConnected => "ERR 203 NOT_CONNECTED",
            ProtocolError::InvalidCommand => "ERR 400 INVALID_COMMAND",
            ProtocolError::InvalidArguments => "ERR 400 INVALID_ARGUMENTS",
            ProtocolError::LineTooLong => "ERR 400 LINE_TOO_LONG",
            ProtocolError::InvalidUtf8 => "ERR 400 INVALID_UTF8",
            ProtocolError::NotInvited => "ERR 403 NOT_INVITED",
            ProtocolError::PlayerNotFound => "ERR 404 PLAYER_NOT_FOUND",
            ProtocolError::GroupNotFound => "ERR 404 GROUP_NOT_FOUND",
            ProtocolError::NotInFight => "ERR 407 NOT_IN_FIGHT",
            ProtocolError::TargetNotInFight => "ERR 407 TARGET_NOT_IN_FIGHT",
            ProtocolError::AlreadyInFight => "ERR 408 ALREADY_IN_FIGHT",
            ProtocolError::NpcAlreadyInFight => "ERR 408 NPC_ALREADY_IN_FIGHT",
            ProtocolError::NotYourTurn => "ERR 409 NOT_YOUR_TURN",
            ProtocolError::FightAlreadyStarted => {
                "ERR 410 FIGHT_ALREADY_STARTED"
            }
            ProtocolError::FightNotStarted => "ERR 411 FIGHT_NOT_STARTED",
            ProtocolError::NpcNotOpponent => "ERR 412 NPC_NOT_OPPONENT",
            ProtocolError::TargetNotFound => "ERR 412 TARGET_NOT_FOUND",
            ProtocolError::ItemNotUsable => "ERR 413 ITEM_NOT_USABLE",
            ProtocolError::ItemInUse => "ERR 414 ITEM_IN_USE",
            ProtocolError::InvalidTarget => "ERR 415 INVALID_TARGET",
            ProtocolError::LocationNotFound => "ERR 416 LOCATION_NOT_FOUND",
            ProtocolError::InternalError(_) => "ERR 902 INTERNAL_ERROR",
        }
    }

    pub fn from_response(line: &str) -> Option<ProtocolError> {
        match line {
            "ERR 201 NAME_IN_USE" => Some(ProtocolError::NameInUse),
            "ERR 301 NO_EXIT" => Some(ProtocolError::NoExit),
            "ERR 401 NOT_IN_GROUP" => Some(ProtocolError::NotInGroup),
            "ERR 402 ALREADY_IN_GROUP" => Some(ProtocolError::AlreadyInGroup),
            "ERR 404 ITEM_NOT_FOUND" => Some(ProtocolError::ItemNotFound),
            "ERR 404 ITEM_NOT_IN_INVENTORY" => {
                Some(ProtocolError::ItemNotInInventory)
            }
            "ERR 404 NPC_NOT_FOUND" => Some(ProtocolError::NpcNotFound),
            "ERR 405 NPC_NOT_HOSTILE" => Some(ProtocolError::NpcNotHostile),
            "ERR 406 NO_QUEST_AVAILABLE" => {
                Some(ProtocolError::NoQuestAvailable)
            }
            "ERR 900 CONNECTION_FAILED" => {
                Some(ProtocolError::ConnectionFailed)
            }
            "ERR 901 SEND_FAILED" => Some(ProtocolError::SendFailed),
            "ERR 202 ALREADY_CONNECTED" => {
                Some(ProtocolError::AlreadyConnected)
            }
            "ERR 203 NOT_CONNECTED" => Some(ProtocolError::NotConnected),
            "ERR 400 INVALID_COMMAND" => Some(ProtocolError::InvalidCommand),
            "ERR 400 INVALID_ARGUMENTS" => {
                Some(ProtocolError::InvalidArguments)
            }
            "ERR 400 LINE_TOO_LONG" => Some(ProtocolError::LineTooLong),
            "ERR 400 INVALID_UTF8" => Some(ProtocolError::InvalidUtf8),
            "ERR 403 NOT_INVITED" => Some(ProtocolError::NotInvited),
            "ERR 404 PLAYER_NOT_FOUND" => Some(ProtocolError::PlayerNotFound),
            "ERR 404 GROUP_NOT_FOUND" => Some(ProtocolError::GroupNotFound),
            "ERR 407 NOT_IN_FIGHT" => Some(ProtocolError::NotInFight),
            "ERR 407 TARGET_NOT_IN_FIGHT" => {
                Some(ProtocolError::TargetNotInFight)
            }
            "ERR 408 ALREADY_IN_FIGHT" => Some(ProtocolError::AlreadyInFight),
            "ERR 408 NPC_ALREADY_IN_FIGHT" => {
                Some(ProtocolError::NpcAlreadyInFight)
            }
            "ERR 409 NOT_YOUR_TURN" => Some(ProtocolError::NotYourTurn),
            "ERR 410 FIGHT_ALREADY_STARTED" => {
                Some(ProtocolError::FightAlreadyStarted)
            }
            "ERR 411 FIGHT_NOT_STARTED" => {
                Some(ProtocolError::FightNotStarted)
            }
            "ERR 412 NPC_NOT_OPPONENT" => Some(ProtocolError::NpcNotOpponent),
            "ERR 412 TARGET_NOT_FOUND" => Some(ProtocolError::TargetNotFound),
            "ERR 413 ITEM_NOT_USABLE" => Some(ProtocolError::ItemNotUsable),
            "ERR 414 ITEM_IN_USE" => Some(ProtocolError::ItemInUse),
            "ERR 415 INVALID_TARGET" => Some(ProtocolError::InvalidTarget),
            "ERR 416 LOCATION_NOT_FOUND" => {
                Some(ProtocolError::LocationNotFound)
            }
            "ERR 902 INTERNAL_ERROR" => {
                Some(ProtocolError::InternalError(String::new()))
            }
            _ => None,
        }
    }

    pub fn to_message(&self) -> &'static str {
        match self {
            ProtocolError::NameInUse => "Name already taken, please retry.",
            ProtocolError::NoExit => "You can't go that way.",
            ProtocolError::NotInGroup => "You are not in a group.",
            ProtocolError::AlreadyInGroup => "Already in a group.",
            ProtocolError::ItemNotFound => "This item is not here.",
            ProtocolError::ItemNotInInventory => "You don't have this item.",
            ProtocolError::NpcNotFound => "This NPC is not here.",
            ProtocolError::NpcNotHostile => "You can't attack this NPC.",
            ProtocolError::NoQuestAvailable => {
                "This NPC has no quest for you."
            }
            ProtocolError::ConnectionFailed => {
                "Connection to the server failed."
            }
            ProtocolError::SendFailed => {
                "The server could not send its response."
            }
            ProtocolError::AlreadyConnected => "You are already connected.",
            ProtocolError::NotConnected => "You must connect first.",
            ProtocolError::InvalidCommand => "Unknown command.",
            ProtocolError::InvalidArguments => {
                "Invalid arguments for this command."
            }
            ProtocolError::LineTooLong => {
                "Line is too long. Need to be max 1024o."
            }
            ProtocolError::InvalidUtf8 => "This message is not valid UTF-8.",
            ProtocolError::NotInvited => "You are not invited to this group.",
            ProtocolError::PlayerNotFound => "This player is not here.",
            ProtocolError::GroupNotFound => "This group does not exist.",
            ProtocolError::NotInFight => "You are not in a fight.",
            ProtocolError::TargetNotInFight => {
                "This player is not in a fight."
            }
            ProtocolError::AlreadyInFight => "You are already in a fight.",
            ProtocolError::NpcAlreadyInFight => {
                "This NPC is already fighting. Use ATTACK JOIN <player>."
            }
            ProtocolError::NotYourTurn => "It is not your turn.",
            ProtocolError::FightAlreadyStarted => {
                "The fight has already started."
            }
            ProtocolError::FightNotStarted => "The fight has not started yet.",
            ProtocolError::NpcNotOpponent => "This NPC is not in your fight.",
            ProtocolError::InternalError(_) => "Internal server error.",
            ProtocolError::TargetNotFound => {
                "The target is not in the same room."
            }
            ProtocolError::ItemNotUsable => {
                "This item can't be used or activated."
            }
            ProtocolError::ItemInUse => "This item is currently in use.",
            ProtocolError::InvalidTarget => {
                "This item cannot be used on this target."
            }
            ProtocolError::LocationNotFound => "This location does not exist.",
        }
    }
}
