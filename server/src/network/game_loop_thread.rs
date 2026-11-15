use std::sync::{Mutex, Arc, mpsc};
use crate::network::struct_client_connections::ClientConnections;
use crate::game::struct_world_data::WorldData;
use crate::protocol::struct_commands::{Command, CommandType};

pub fn game_loop_thread(
    world_data: &Arc<Mutex<WorldData>>,
    client_connections: &Arc<Mutex<ClientConnections>>,
    server_box_rx: mpsc::Receiver<Command>
) {
    let tick_duration = std::time::Duration::from_millis(16); // 60hz
    loop {
        let tick_start = std::time::Instant::now();

        for mut command in server_box_rx.try_iter() {
            let mut world = world_data.lock().unwrap();
            let username = command.username.clone();
            if let Ok((cmd_result, event_result)) = world
            .handle_command(&mut command) {
                let mut connections = client_connections
                .lock()
                .unwrap();
                if command.command_type == CommandType::Connect {
                    let sender = connections.remove(command.username.clone());
                    if let Some(tx) = sender {
                        connections.add(command.parameters[0].clone(), tx);
                    }
                    let to_send = format!("CLIENT CONNECT {}", command.parameters[0].clone());
                    let _ = connections.send_event_result(&command.parameters[0].clone(), to_send);
                }
                if let Ok(line_result) = cmd_result.to_response() {
                    let message = format!("{}\n", line_result);
                    let _ = connections.send_event_result(&username, message);


                    if let Some(events) = event_result {
                        for event in events {
                            if let Ok((line_event, recipients)) = world.encode_event(event) {
                                for player in recipients.iter() {
                                    let _ = connections.send_event_result(player, line_event.clone());
                                }
                            }
                        }
                    }
                }

                if command.command_type == CommandType::Quit {
                    let _ = connections.send_event_result(&username, "CLIENT QUIT".to_string());
                }

                drop(connections);
            }
        }

        let tick_timer = tick_start.elapsed();
        
        if tick_timer < tick_duration {
            std::thread::sleep(tick_duration - tick_timer);
        } else {
            eprintln!("Warning: tick overflowed duration {:#?}\n", tick_timer);
        }
    }
}