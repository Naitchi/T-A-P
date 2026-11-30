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
    InfoDisplay,
    TryMove,
    CheckCoord,
    Use,
}

#[derive(Clone, Debug)]
pub struct Command {
    pub command_type: CommandType,
    pub parameters: Vec<String>,
    pub username: String,
}

// impl Command {
//     pub fn check_param(&self) -> Result<(), ProtocolError> {
//         let check_len = |size: i32, parameters: &Vec<String> | -> Result<(), ProtocolError> {
//             if parameters.len() != size {
//                 return Err(ProtocolError::InvalidArguments)
//             }
//             Ok(())
//         };
//         let result = match self.command_type {
//             CommandType::Connect => check_len(0, &self.parameters),
//             CommandType::Look => check_len(0, &self.parameters),
//             CommandType::Move => {

//                 let dir = vec!["NORTH", "SOUTH", "EAST", "WEST"];
//                 if !dir.contains(&self.parameters[0].to_uppercase().as_str()) {
//                         return Err(ProtocolError::InvalidArguments)
//                 }
//             },
//             CommandType::Chat => {
//                 let scope = vec!["GLOBAL", "ROOM", "GROUP"];
//                 if self.parameters.len() != 2 ||
//                     !scope.contains(&self.parameters[0].to_uppercase().as_str()) {
//                         return Err(ProtocolError::InvalidArguments)
//                     }
//             },
//             CommandType::Take => {
//                 if self.parameters.
//             }
//         }
//         result
//     }
    
// }