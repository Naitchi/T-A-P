// use shared::protocol::ServerEvent;

// fn handle_event(event: Option<ServerEvent>) -> Option<HashMap<String, String>> {
//     let mut dict_result: HashMap<String, String>;
//     if let Some(event) = event {
//         match event {
//             ServerEvent::PlayerEnterRoom { name, room_name } => {
//                 println!("{name} entre dans la salle {room_name}");
//             }

//             ServerEvent::PlayerMoved { name, from, to } => {
//                 println!("{name} se déplace de {from:?} vers {to:?}");
//             }

//             ServerEvent::PlayerLeftRoom { name, room_name } => {
//                 println!("{name} quitte la salle {room_name}");
//             }

//             ServerEvent::PlayerAttacked { attacker, target } => {
//                 println!("{attacker} attaque {target}");
//             }

//             ServerEvent::GroupInvit { group_name, from_name, to_name } => {
//                 println!("{from_name} invite {to_name} dans le groupe {group_name}");
//             }
//         }
//     }
//     else {
//         return None
//     }
// }

// //TODO
// fn event_group_invit()