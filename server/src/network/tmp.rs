// C'est ta NOUVELLE BOUCLE DE TICK CENTRALISÉE (60 Hz)
loop {
    // 1. Début du tick : on lance le chronomètre
    let tick_start = std::time::Instant::now();

    // =========================================================================
    // TON CODE ICI (La phase de traitement en masse)
    // =========================================================================
    // try_iter() aspire TOUTES les commandes arrivées dans la channel depuis 16ms.
    // Dès qu'elle a fini de lire ce qui était stocké, la boucle 'for' s'arrête.
    for mut command in rx.try_iter() {
        let mut world = world_data.lock().unwrap();
        
        if let Ok((cmd_result, event_result)) = world.handle_command(&mut command) {
            let mut connections = client_connections.lock().unwrap();

            // 1. Répondre à l'auteur
            if let Ok(line) = cmd_result.to_response() {
                let _ = connections.send_event_result(&command.username, format!("{}\n", line));
            }

            // 2. Broadcast des événements
            if let Some(events) = event_result {
                for event in events {
                    if let Ok((line, recipients)) = world.encode_event(event) {
                        for player in recipients.iter() {
                            let _ = connections.send_event_result(player, line.clone());
                        }
                    }
                }
            }
        }
    } // <-- La boucle 'for' s'arrête ici. Toutes les commandes du tick sont traitées.
    
    // =========================================================================
    // ÉTAPE DE SIMULATION GLOBALE (Optionnelle)
    // =========================================================================
    // Une fois les commandes des joueurs appliquées, tu peux faire avancer ton monde :
    // world_data.lock().unwrap().update_physics();

    // =========================================================================
    // CONTRÔLE DU TICKRATE (Cadencement)
    // =========================================================================
    // 2. On regarde combien de temps a pris TON code (vidage de la channel + calculs)
    let temps_calcul = tick_start.elapsed();
    let duree_tick_cible = std::time::Duration::from_millis(16); // Objectif 60Hz

    // 3. On applique la sécurité temporelle pour maintenir le rythme
    if temps_calcul < duree_tick_cible {
        // Si ton code a pris 2ms, le serveur dort pendant 14ms pour économiser le CPU
        std::thread::sleep(duree_tick_cible - temps_calcul);
    } else {
        // Si ton code a pris plus de 16ms, on ne dort pas pour essayer de rattraper le retard
        eprintln!("Warning: Simulation tick overflowed! Took {:?}", temps_calcul);
    }
} // <-- Fin du tick actuel, le serveur repart immédiatement au début du tick suivant !


// client loop 
for line in reader.lines() {
    // ... décodage de la ligne en `Command` ...
    let mut command = decode(&line).unwrap();
    command.username = username.clone();

    // Envoi direct de la commande brute au thread unique
    if server_inbox_tx.send(command).is_err() {
        break; 
    }
}
// Déconnexion réseau -> Envoi d'un signal Quit artificiel pour le nettoyage
let _ = server_inbox_tx.send(Command {
    command_type: CommandType::Quit,
    parameters: vec![],
    username,
});