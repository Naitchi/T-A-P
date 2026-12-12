use std::vec;

use shared::protocol::ProtocolError;

#[derive(Debug, PartialEq, Clone, Eq, Hash)]
pub enum CommandType {
    Connect,
    Look,
    Move,
    Chat,
    Take,
    Drop,
    Inventory,
    Talk,
    Attack,
    Status,
    Quest,
    Quests,
    Who,
    Group,
    Quit,
    TryMove,
    Use,
    Open,
}

#[derive(Clone, Debug)]
pub struct Command {
    pub command_type: CommandType,
    pub parameters: Vec<String>,
    pub username: String,
}

impl Command {
    pub fn check_len(size: usize, parameters: &Vec<String>) -> Result<(), ProtocolError> {
        if parameters.len() != size {
            return Err(ProtocolError::InvalidArguments);
        }
        Ok(())
    }

    pub fn check_param(&self) -> Result<(), ProtocolError> {
        let result = match self.command_type {
            CommandType::Connect => {
                if Command::check_len(1, &self.parameters).is_ok()
                    || Command::check_len(2, &self.parameters).is_ok()
                {
                    Ok(())
                } else {
                    Err(ProtocolError::InvalidArguments)
                }
            }
            CommandType::Look => Command::check_len(0, &self.parameters),
            CommandType::Move => {
                Command::check_len(1, &self.parameters)?;
                let dir = vec!["NORTH", "SOUTH", "EAST", "WEST"];
                if !dir.contains(&self.parameters[0].to_uppercase().as_str()) {
                    Err(ProtocolError::InvalidArguments)
                } else {
                    Ok(())
                }
            }
            CommandType::Chat => {
                let scope = vec!["GLOBAL", "ROOM", "GROUP"];
                if !scope.contains(&self.parameters[0].to_uppercase().as_str()) {
                    Err(ProtocolError::InvalidArguments)
                } else {
                    Ok(())
                }
            }
            CommandType::Take => {
                if self.parameters.len() < 1 {
                    Err(ProtocolError::InvalidArguments)
                }
                else {
                    Ok(())
                }
            },
            CommandType::Drop => {
                if self.parameters.len() < 1 {
                    Err(ProtocolError::InvalidArguments)
                }
                else {
                    Ok(())
                }
            },
            CommandType::Inventory => Command::check_len(0, &self.parameters),
            CommandType::Talk => Command::check_len(1, &self.parameters),
            CommandType::Attack => {
                if !(1..=3).contains(&self.parameters.len()) {
                    Err(ProtocolError::InvalidArguments)
                } else {
                    Ok(())
                }
            }
            CommandType::Status => Command::check_len(0, &self.parameters),
            CommandType::Quest => {
                if Command::check_len(1, &self.parameters).is_ok() {
                    Ok(())
                } else if Command::check_len(2, &self.parameters).is_ok() {
                    if self.parameters[0] != "COMPLETE" {
                        return Err(ProtocolError::InvalidArguments);
                    } else {
                        return Ok(());
                    }
                } else {
                    Err(ProtocolError::InvalidArguments)
                }
            }
            CommandType::Quests => Command::check_len(0, &self.parameters),
            CommandType::Who => Command::check_len(0, &self.parameters),
            CommandType::Group => {
                if Command::check_len(1, &self.parameters).is_err()
                    && Command::check_len(2, &self.parameters).is_err()
                {
                    Err(ProtocolError::InvalidArguments)
                } else {
                    Ok(())
                }
            }
            CommandType::Quit => Command::check_len(0, &self.parameters),
            CommandType::TryMove => {
                let dir = vec!["N", "S", "E", "W", "NE", "NW", "SE", "SW"];
                if self.parameters.len() < 1 {
                    Err(ProtocolError::InvalidArguments)
                } else {
                    let result = match self.parameters[0].as_str() {
                        "START" => {
                            if self.parameters.len() == 2 {
                                if dir.contains(&self.parameters[1].to_uppercase().as_str()) {
                                    Ok(())
                                } else {
                                    Err(ProtocolError::InvalidArguments)
                                }
                            } else {
                                Err(ProtocolError::InvalidArguments)
                            }
                        }
                        "STOP" => {
                            if self.parameters.len() != 1 {
                                Err(ProtocolError::InvalidArguments)
                            } else {
                                Ok(())
                            }
                        }
                        _ => Err(ProtocolError::InvalidArguments),
                    };
                    result
                }
            }
            CommandType::Use => {
                Command::check_len(3, &self.parameters)?;
                let options = vec!["CONSUM", "EQUIP"];
                if !options.contains(&self.parameters[0].to_uppercase().as_str()) {
                    Err(ProtocolError::InvalidArguments)
                } else {
                    Ok(())
                }
            }
            CommandType::Open => Command::check_len(2, &self.parameters),
        };
        result
    }
}
