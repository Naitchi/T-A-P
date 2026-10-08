Voici une série d'exercices à faire sur ton compteur, du plus simple au plus complexe. Chaque niveau ajoute une brique dont tu auras besoin pour le vrai CLI. Je te donne les pistes, pas les solutions. Fais-les un par un, avec un cargo run-client et un commit après chacun : ça t'entraîne aussi aux messages de commit.

Échauffement
0. Harmoniser les Result. Ton fichier écrit io::Result dans run et handle_events, mais Result tout court dans main, et il importe à la fois std::io et std::io::Result. Choisis une seule forme partout et retire l'import devenu inutile.

Niveau 1 : modifier les touches et le style
1. Nouvelles touches. ↑ et ↓ font +10 et -10, r remet à 0, et Esc quitte en plus de q.

Piste : KeyCode::Up, KeyCode::Esc, KeyCode::Char('r').
Vérifie : à 250, ↑ doit afficher 255 sans planter.
2. Une couleur selon la valeur. Vert en dessous de 100, jaune en dessous de 200, rouge au-delà.

Piste : un match ou un if qui renvoie le texte déjà coloré (.green(), .red()…).
3. Mettre à jour la barre d'instructions en bas pour qu'elle affiche les nouvelles touches.

Niveau 2 : la mise en page
4. Couper l'écran en deux. Le compteur en haut, et en bas un bloc vide de 3 lignes avec le titre « Log ».

```rust
use ratatui::{
    crossterm::event::{self, Event, KeyCode},
    layout::{Constraint, Layout},
    widgets::{Block, Paragraph},
    Frame,
};

fn main() -> std::io::Result<()> {
    ratatui::run(|terminal| loop {
        terminal.draw(draw)?;
        if let Event::Key(key) = event::read()? {
            if key.code == KeyCode::Char('q') {
                return Ok(());
            }
        }
    })
}

fn draw(frame: &mut Frame) {
    let [gauche, droite] =
        Layout::horizontal([Constraint::Percentage(50), Constraint::Percentage(50)])
            .areas(frame.area());

    frame.render_widget(
        Paragraph::new("Bonjour !").block(Block::bordered().title("Gauche")),
        gauche,
    );
    frame.render_widget(
        Paragraph::new("Appuie sur q pour quitter").block(Block::bordered().title("Droite")),
        droite,
    );
}
```
Piste : Layout::vertical([Constraint::Min(1), Constraint::Length(3)]), puis .areas(area).
5. Un historique. Ajoute un log: Vec<String> dans App. Chaque action y ajoute une ligne, par exemple "+1 → 4" ou "reset". Affiche le log dans la grande zone et déplace le compteur dans le titre.

Vérifie : fais 50 actions. Qu'arrive-t-il aux lignes qui ne tiennent plus à l'écran ?
6. Le défilement. PageUp et PageDown font défiler le log.

Piste : un champ scroll: u16 dans App, et Paragraph::scroll((self.scroll, 0)).
Bonus : quand une nouvelle ligne arrive, le log descend tout seul en bas. Calcule-le à partir du nombre de lignes et de area.height.
Niveau 3 : le menu
7. Le menu en bas. Les options sont +1, -1, Reset et Quit. ← et → changent l'option sélectionnée, Entrée l'exécute. ← et → ne modifient plus directement le compteur.

Piste : Tabs::new(...).select(self.selected).highlight_style(...).
Ensuite, remplace les chaînes par un enum Action avec ALL et label(), comme dans ton ancien menu.rs. Pense cette fois à Copy et pub.
8. Revenir au début du menu. → sur la dernière option revient à la première, et ← sur la première va à la dernière.

Piste : le modulo %. Attention, selected - 1 sur un usize qui vaut 0 fait paniquer le programme. Trouve une formule qui ne soustrait jamais sous 0.
Niveau 4 : la saisie
9. Un popup de saisie. Ajoute une option Set…. Entrée ouvre un popup où on tape un nombre. Entrée valide et met cette valeur dans le compteur, Esc annule.

Piste : enum Mode { Menu, Input } et input: String dans App. KeyCode::Char(c) ajoute un caractère, Backspace en retire un. Pour le popup : le widget Clear (qui efface la zone), puis un Block centré (avec Layout et .flex(Flex::Center)).
Le piège : en mode saisie, taper q doit écrire « q » dans le champ, pas quitter le programme. Les touches doivent dépendre du mode.
Vérifie : tape 300, puis abc. Un message d'erreur doit apparaître dans le log, sans plantage. Regarde du côté de input.parse::<u8>().
Niveau 5 : préparer le réseau
10. Un faux serveur. Un thread envoie toutes les 2 secondes un message dans un channel, par exemple "EVT GLOBAL CHAT bot coucou #3". La boucle principale l'ajoute au log.

Piste : std::sync::mpsc::channel, thread::spawn, thread::sleep. Remplace event::read() par event::poll(Duration::from_millis(50)), et lis le channel avec try_recv() à chaque tour.
Vérifie : les messages doivent arriver même quand tu ne touches à rien, et même pendant que le popup de saisie est ouvert. C'est exactement l'exigence du sujet : « keeps receiving events while waiting for user input ».
11. (Bonus) Des tests sans terminal. Écris des tests pour handle_key_event :


let mut app = App::default();
app.handle_key_event(KeyCode::Right.into());
assert_eq!(app.counter, 1);
Lance-les avec cargo test -p client --bin cli. Teste au moins le blocage à 0 et à 255, le passage de la dernière option à la première, et le q en mode saisie.
Après l'exercice 10, tu auras toutes les briques du vrai CLI : le log qui défile, le menu, le popup et la réception asynchrone. Il restera à remplacer le faux serveur par net.rs.

Quand tu as fini un exercice, envoie-le-moi si tu veux : je te ferai une relecture, sans te donner la solution des suivants.
