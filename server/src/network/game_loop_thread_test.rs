
use crate::game::struct_world_data::WorldData;
use crate::network::server::send_error;
use crate::network::struct_client_connections::ClientConnections;
use crate::protocol::struct_commands::{Command, CommandType};

use std::sync::{mpsc, Arc, Mutex};
use std::time::{Duration, Instant};
use std::thread;

const TICK_RATE: f64 = 1.0 / 60.0;
const MAX_CATCH_UP_STEPS: u32 = 5;

pub fn game_loop_thread(
    world_data: &Arc<Mutex<WorldData>>,
    client_connections: &Arc<Mutex<ClientConnections>>,
    server_box_rx: mpsc::Receiver<Command>,
) {
    let fix_delta = Duration::from_secs_f64(TICK_RATE);

    let mut previous_time = Instant::now();
    let mut accumulator = Duration::ZERO;

    loop {
        // 1. Calcul du temps réellement écoulé
        let now = Instant::now();
        let frame_time = now.duration_since(previous_time);
        previous_time = now;

        accumulator += frame_time;

        let mut connections = client_connections.lock().unwrap();
        let mut world = world_data.lock().unwrap();

        // 2. Traitement des commandes réseau
        for mut command in server_box_rx.try_iter().take(MAX_COMMANDS_PER_LOOP) {
            // Conserve ici ton traitement actuel des commandes.
            // world.handle_command(&mut command)...
        }

        // 3. Simulation à fréquence fixe
        let mut updates = 0;

        while accumulator >= fix_delta && updates < MAX_STEPS {
            world.update_player_movement(fix_delta);

            accumulator -= fix_delta;
            updates += 1;
        }

        drop(connections);
        drop(world);

        // 4. Gestion du retard
        if accumulator >= fix_delta {
            eprintln!("Server simulation is behind: {:?}", accumulator);

            // Ne pas dormir : continuer le rattrapage.
            continue;
        }

        // 5. Dormir uniquement si nous sommes en avance
        let sleep_time = fix_delta - accumulator;

        std::thread::sleep(sleep_time);
    }
}