use crate::game::struct_world_data::WorldData;
use crate::network::server::send_error;
use crate::network::struct_client_connections::ClientConnections;
use crate::protocol::struct_commands::{Command, CommandType};
use std::sync::{mpsc, Arc, Mutex};

pub fn game_loop_thread(
    world_data: &Arc<Mutex<WorldData>>,
    client_connections: &Arc<Mutex<ClientConnections>>,
    server_box_rx: mpsc::Receiver<Command>,
) {
    let tick_duration = std::time::Duration::from_millis(16); // 60hz
    loop {
        let tick_start = std::time::Instant::now();
        let mut connections = client_connections.lock().unwrap();
        let mut world = world_data.lock().unwrap();
        for mut command in server_box_rx.try_iter() {
            let username = command.username.clone();

            let cmd_result = world.handle_command(&mut command);

            match cmd_result {
                Ok((cmd_result, event_result)) => {
                    if let Ok(line_result) = cmd_result.to_response() {
                        let message = format!("{}\n", line_result);
                        let _ = connections.send_event_result(&username, message);

                        if command.command_type == CommandType::Connect {
                            let sender = connections.remove(command.username.clone());
                            if let Some(tx) = sender {
                                connections.add(command.parameters[0].clone(), tx);
                            }
                            let to_send =
                                format!("CLIENT CONNECT {}", command.parameters[0].clone());
                            let _ = connections
                                .send_event_result(&command.parameters[0].clone(), to_send);
                        }

                        if let Some(events) = event_result {
                            for event in events {
                                if let Ok((line_event, recipients)) = world.encode_event(event) {
                                    for player in recipients.iter() {
                                        let _ = connections
                                            .send_event_result(player, line_event.clone());
                                    }
                                }
                            }
                        }
                    }

                    if command.command_type == CommandType::Quit {
                        let _ = connections.send_event_result(&username, "CLIENT QUIT".to_string());
                    }
                }
                Err(error) => {
                    if let Ok(tx) = connections.get_sender(username.clone()) {
                        send_error(&tx, &error);
                    } else {
                        eprintln!("Cannot send error: user '{}' is unknown", username);
                    }
                }
            }
        }
        drop(connections);
        drop(world);

        let tick_timer = tick_start.elapsed();

        if tick_timer < tick_duration {
            std::thread::sleep(tick_duration - tick_timer);
        } else {
            eprintln!("Warning: tick overflowed duration {:#?}\n", tick_timer);
        }
    }
}
