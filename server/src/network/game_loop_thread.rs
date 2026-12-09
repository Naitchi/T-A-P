use crate::game::struct_world_data::WorldData;
use crate::network::server::send_error;
use crate::network::struct_client_connections::ClientConnections;
use crate::protocol::struct_commands::{Command, CommandType};
use crate::utils::lock::lock_or_recover;
use crate::utils::logger::{log, Level};
use serde_json::json;
use std::sync::{mpsc, Arc, Mutex};
use std::time::{Duration, Instant};
use shared::const_def::TICK_RATE;

// const TICK_RATE: f64 = 1.0 / 60.0;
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

        let mut connections = lock_or_recover(client_connections);
        let mut world = lock_or_recover(world_data);
        for mut command in server_box_rx.try_iter() {
            // .take(max_cmd_per_loop) par securité on peut limiter le nombre de cmd

            let username = command.username.clone();

            let cmd_result = world.handle_command(&mut command);

            match cmd_result {
                Ok((cmd_result, event_result)) => {
                    match cmd_result.to_response() {
                        Ok(line_result) => {
                            let message = format!("{}\n", line_result);
                            if connections
                                .send_event_result(&username, message)
                                .is_ok()
                            {
                                log(
                                    Level::Info,
                                    "response_sent",
                                    json!({ "player": username, "line": line_result }),
                                );
                            }

                            if command.command_type == CommandType::Connect {
                                let sender = connections
                                    .remove(command.username.clone());
                                if let Some(tx) = sender {
                                    connections.add(
                                        command.parameters[0].clone(),
                                        tx,
                                    );
                                }
                                let to_send = format!(
                                    "CLIENT CONNECT {}",
                                    command.parameters[0].clone()
                                );
                                let _ = connections.send_event_result(
                                    &command.parameters[0].clone(),
                                    to_send,
                                );
                            }

                            if let Some(events) = event_result {
                                for event in events {
                                    match world.encode_event(event) {
                                        Ok((line_event, recipients)) => {
                                            if !recipients.is_empty() {
                                                log(
                                                    Level::Info,
                                                    "event_sent",
                                                    json!({
                                                        "line": line_event,
                                                        "recipients": recipients,
                                                    }),
                                                );
                                            }
                                            for player in recipients.iter() {
                                                let _ = connections
                                                    .send_event_result(
                                                        player,
                                                        line_event.clone(),
                                                    );
                                            }
                                        }
                                        Err(error) => log(
                                            Level::Warn,
                                            "event_not_sent",
                                            json!({ "player": username, "error": format!("{:?}", error) }),
                                        ),
                                    }
                                }
                            }
                        }
                        Err(error) => log(
                            Level::Error,
                            "response_not_sent",
                            json!({ "player": username, "error": error.to_string() }),
                        ),
                    }

                    if command.command_type == CommandType::Quit {
                        let _ = connections.send_event_result(
                            &username,
                            "CLIENT QUIT".to_string(),
                        );
                    }
                }
                Err(error) => {
                    if let Ok(tx) = connections.get_sender(username.clone()) {
                        send_error(&tx, &error, &username);
                    } else {
                        log(
                            Level::Error,
                            "error_not_delivered",
                            json!({ "player": username, "line": error.to_response() }),
                        );
                    }
                }
            }
        }

        let mut updates = 0;
        // println!("{:#?}", fix_delta);
        while count_late >= fix_delta && updates < MAX_STEPS {
            if let Ok(events) = world.update_players_movement(fix_delta) {
                for event in events {
                    if let Ok((line_event, recipients)) =
                        world.encode_event(event)
                    {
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
            log(
                Level::Warn,
                "tick_late",
                json!({ "late_ms": count_late.as_millis() as u64 }),
            );

            continue;
        }
        let sleep_time = fix_delta - count_late;
        std::thread::sleep(sleep_time);
    }
}
