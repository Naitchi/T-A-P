use shared::protocol::EventResponse::{self, GroupInvit};
use crate::network::struct_client_connections::ClientConnections;

impl ClientConnections {
    pub fn send_event_response(self, request: EventResponse) {
        let message = match serde_json::to_string(&request) {
            Ok(message) => message,
            Err(err) => {
                println!("Error during serialize: {err}");
                return;
            }
        };
        
        match request {
            EventResponse::GroupInvit { ref to_name, ..} => {
                if let Some(tx) = self.get_tx(to_name) {
                    if let Err(err) = tx.send(message) {
                        eprintln!("Error during send group invit: {err}");
                    }
                }
            }
        }
    }
}
    //     match request {
    //         EventResponse::GroupInvit {group_name, from_name, ref to_name, accepted } =>
    //         {
    //             if let Some(tx) = self.get_tx(&to_name) {
    //                 let message = match serde_json::to_string(&request) {
    //                     Ok(message) => message,
    //                     Err(message) => {
    //                         println!("Error serialize: {}.", message);
    //                         return;
    //                     }
    //                 };
    //                 if let Err(err) = tx.send(message) {
    //                     println!("Error send message: {err}");
    //                 }
    //             }
    //         }
    //     }
    // }
