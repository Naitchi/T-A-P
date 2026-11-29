use crate::game::struct_world_data::WorldData;
use crate::network::server::send_error;
use crate::network::struct_client_connections::ClientConnections;
use crate::protocol::struct_commands::{Command, CommandType};
use std::sync::{mpsc, Arc, Mutex};
use std::time::{Duration, Instant};


const TICK_RATE: f64 = 1.0 / 60.0;
const MAX_STEPS: u32 = 5;


pub fn game_loop_thread(
    world_data: &Arc<Mutex<WorldData>>,
    client_connections: &Arc<Mutex<ClientConnections>>,
    server_box_rx: mpsc::Receiver<Command>,
) {
    // let tick_duration = std::time::Duration::from_millis(16); // 60hz
    let fix_delta = Duration::from_secs_f64(TICK_RATE);
    let mut previous_time = Instant::now();
    let mut count_late = Duration::ZERO;
    loop {
        let loop_start = std::time::Instant::now();
        let frame_time = loop_start.duration_since(previous_time);
        previous_time = loop_start;
        count_late += frame_time;


        let mut connections = client_connections.lock().unwrap();
        let mut world = world_data.lock().unwrap();
        for mut command in server_box_rx.try_iter() { 
            // .take(max_cmd_per_loop) par securité on peut limiter le nombre de cmd

            let username = command.username.clone();
            println!("debug {:#?}", command);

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
                        eprintln!("Cannot send error: user '{}'", username);
                    }
                }
            }
        }

        // TODO rajouter la simulation ici 
        let mut updates = 0;

        while count_late >= fix_delta
            && updates < MAX_STEPS
        {
            if let Ok(events) = world.update_players_movement(fix_delta){
                for event in events {
                    if let Ok((line_event, recipients)) = world.encode_event(event) {
                        for player in recipients.iter() {
                            let _ = connections
                                .send_event_result(player, line_event.clone());
                        }
                    }
                }
            }
            count_late -= fix_delta;
            updates += 1;
        }
        drop(connections);
        drop(world);
        if count_late >= fix_delta {
            eprintln!("Server simulation is late. Remaining: {:?}", count_late);

            continue;
        }
        let sleep_time = fix_delta - count_late;
        std::thread::sleep(sleep_time);

    }
}
