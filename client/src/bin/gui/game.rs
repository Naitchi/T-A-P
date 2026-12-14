use crate::assets::*;
use crate::color_def::BACKGROUND_COLOR;
use crate::drawing_utils::*;
use crate::graphical_entity::GraphicEntity;
use client::net::ServerListener;
use macroquad::prelude::*;
use shared::const_def::*;
use shared::entity_state::EntityState;
use shared::protocol::*;
use shared::struct_fight::Fight;
use shared::tiles_enum::Tile;
use std::collections::HashMap;
use std::net::TcpStream;
use std::sync::mpsc::Receiver;
use std::time::Instant;
pub struct FightGUI {
    pub fight_scene: Option<Fight>,
    pub target: Option<String>,
    pub selected_fight_item: Option<String>,
    pub fight_equipement_scroll: f32,
    pub fight_consumable_scroll: f32,
    pub fight_logs: Vec<String>,
}

impl FightGUI {
    pub fn push_log(&mut self, message: String) {
        self.fight_logs.push(message);
        if self.fight_logs.len() > 100 {
            let excess = self.fight_logs.len() - 100;
            self.fight_logs.drain(..excess);
        }
    }
}

#[derive(PartialEq, Clone, Copy)]
pub enum InventoryCategory {
    All,
    Consumable,
    Currency,
    Equipement,
    Special,
}

impl InventoryCategory {
    pub fn matches_category(item: &ItemView, category: InventoryCategory) -> bool {
        match category {
            InventoryCategory::All => true,
            InventoryCategory::Consumable => {
                matches!(&item.item_type, ItemTypeView::Consumable(_))
            }
            InventoryCategory::Currency => {
                matches!(&item.item_type, ItemTypeView::Currency(_))
            }
            InventoryCategory::Equipement => {
                matches!(&item.item_type, ItemTypeView::Equipement(_))
            }
            InventoryCategory::Special => {
                matches!(&item.item_type, ItemTypeView::Special(_))
            }
        }
    }
}

pub struct InventoryGUI {
    pub inventory_scroll: f32,
    pub category: InventoryCategory,
}

pub struct ChatDungeon {
    pub chats: Vec<(String, Instant)>,
    pub logs: Vec<String>,
    pub current_message: String,
}

#[derive(Debug)]
pub struct EntitiesGui {
    pub player_name: String,
    pub entities: Vec<GraphicEntity>,
    pub npcs: Vec<EntityState>,
    pub players: Vec<EntityState>,
    pub stuff_texture: Texture2D,
    pnj_texture: Texture2D,
    player_texture: Texture2D,
    players_connected: u32,
    pub players_in_room: u32,
}

impl EntitiesGui {
    pub fn player(&self) -> Option<&GraphicEntity> {
        self.entities.iter().find(|e| e.name == self.player_name)
    }

    pub fn player_mut(&mut self) -> Option<&mut GraphicEntity> {
        let name = &self.player_name;
        self.entities.iter_mut().find(|e| &e.name == name)
    }
}

pub struct WorldGUI {
    pub map_objects: Vec<Vec<Vec<Tile>>>,
    pub texture_items: Texture2D,
    pub texture_tile: Texture2D,
    pub tile_width: f32,
    pub tile_height: f32,
    pub items: Vec<ItemView>,
}

pub struct Game {
    pub writer: TcpStream,
    event_box: Option<Receiver<String>>,
    pub display_quests: bool,
    pub zoom: f32,
    pub loading_screen: bool,
    pub ts_direction: HashMap<char, Instant>,
    pub is_moving: bool,
    pub direction: Vec<char>,
    pub last_direction: String,
    pub nb_dots: u32,
    pub paused: bool,
    pub draw_interaction_button: bool,

    pub s_fight: FightGUI,
    pub s_inventory: InventoryGUI,
    pub s_chat: ChatDungeon,
    pub s_entities: EntitiesGui,
    pub s_world: WorldGUI,
}

impl ServerListener for Game {
    fn event_box(&self) -> &Option<Receiver<String>> {
        &self.event_box
    }

    fn handle_server_line(&mut self, line: String) {
        if line.starts_with("OK Quest") {
            return;
        }
        if line.starts_with("EVT SERVER PLAYER DISCONNECTED")
            || line.starts_with("EVT SERVER PLAYER CONNECTED")
        {
            self.send_command("WHO");
            return;
        }
        if let Some(rest) = line.strip_prefix("OK players=") {
            if let Ok(n) = rest.parse::<u32>() {
                if n != self.s_entities.players_connected {
                    self.s_entities.players_connected = n;
                } else {
                    return;
                }
            }
        }
        match ServerMessage::from_response(&line) {
            Some(ServerMessage::Event(ServerEvent::UpdatePlayerState(state))) => {
                if let Some(p) = self.s_entities.player_mut() {
                    p.update_from_server(&state);
                } else {
                    let texture = self.s_entities.player_texture.clone();
                    let entity = Game::create_entity(&state, texture);
                    self.s_entities.entities.push(entity);
                }
            }
            Some(ServerMessage::Event(ServerEvent::UpdateFight(fight))) => {
                if let Some(p) = self.s_entities.player_mut() {
                    p.flip = true;
                }
                self.interpret_fight(fight);
            }
            Some(ServerMessage::Event(ServerEvent::UpdatePlayerEquipement(update_equipement))) => {
                for entity in self.s_entities.entities.iter_mut() {
                    if entity.name == update_equipement.entity_name {
                        entity.equipement = update_equipement.equipement.clone()
                    }
                }
            }
            Some(ServerMessage::Event(ServerEvent::UpdatePlayerMovement(update_move))) => {
                self.interpret_movement(update_move);
            }
            Some(ServerMessage::Event(ServerEvent::RoomLeave(player))) => {
                self.interpret_leave(&player);
                self.interpret_message(ServerMessage::Event(ServerEvent::RoomLeave(player)))
            }
            Some(ServerMessage::Event(ServerEvent::RoomEnter(player))) => {
                self.interpret_message(ServerMessage::Event(ServerEvent::RoomEnter(player)))
            }
            Some(ServerMessage::Event(ServerEvent::UpdateRoom(room))) => {
                self.interpret_room(room);
            }
            Some(ServerMessage::Event(ServerEvent::UpdateInventory(event))) => {
                self.interpret_inventory(event);
            }
            Some(ServerMessage::Event(ServerEvent::UpdateQuests(event))) => {
                self.interpret_quests(event);
            }
            Some(ServerMessage::Event(ServerEvent::FightLog(fight_log))) => {
                if let Some(message) =
                    ServerMessage::Event(ServerEvent::FightLog(fight_log.clone())).to_message()
                {
                    self.s_fight.push_log(message);
                }
                self.interpret_fight_log(fight_log);
            }
            Some(message) => {
                self.interpret_message(message);
            }
            None => println!("ERR PARSING: {:?}", line),
        }
    }
}

impl Game {
    pub async fn init(
        player_name: String,
        writer: TcpStream,
        event_box: Option<Receiver<String>>,
    ) -> Game {
        let texture_items: Texture2D = load_texture("data/assets/items_assets.png").await.unwrap();
        texture_items.set_filter(FilterMode::Nearest);
        let texture_tile: Texture2D = load_texture("data/assets/tiles_assets.png").await.unwrap();
        texture_tile.set_filter(FilterMode::Nearest);
        let pnj_texture = load_texture("data/assets/pnj_assets.png").await.unwrap();
        pnj_texture.set_filter(FilterMode::Nearest);
        let player_texture = load_texture("data/assets/player_assets.png").await.unwrap();
        player_texture.set_filter(FilterMode::Nearest);
        let stuff_texture = load_texture("data/assets/stuff_assets.png").await.unwrap();
        stuff_texture.set_filter(FilterMode::Nearest);
        let s_fight = FightGUI {
            fight_scene: None,
            target: None,
            selected_fight_item: None,
            fight_consumable_scroll: 0.0,
            fight_equipement_scroll: 0.0,
            fight_logs: vec![],
        };
        let s_inventory = InventoryGUI {
            inventory_scroll: 0.0,
            category: InventoryCategory::All,
        };
        let s_chat = ChatDungeon {
            chats: vec![],
            logs: vec![],
            current_message: "".to_string(),
        };
        let s_entities = EntitiesGui {
            player_name,
            entities: vec![],
            npcs: vec![],
            players: vec![],
            pnj_texture,
            player_texture,
            players_connected: 0,
            players_in_room: 0,
            stuff_texture,
        };
        let tile_width: f32 = texture_tile.width() / NB_OF_CELL;
        let tile_height: f32 = texture_tile.height() / NB_OF_CELL;
        let s_world = WorldGUI {
            map_objects: vec![],
            texture_tile,
            texture_items,
            tile_width,
            tile_height,
            items: vec![],
        };
        let ts_direction = HashMap::from([
            ('N', Instant::now()),
            ('S', Instant::now()),
            ('E', Instant::now()),
            ('W', Instant::now()),
        ]);
        Game {
            writer,
            event_box,
            display_quests: false,
            zoom: 1.0,
            loading_screen: true,
            ts_direction,
            direction: Vec::new(),
            last_direction: "".to_string(),
            nb_dots: 0,
            paused: false,
            draw_interaction_button: true,
            is_moving: false,
            s_fight,
            s_inventory,
            s_chat,
            s_entities,
            s_world,
        }
    }

    fn create_entity(player_state: &EntityState, texture: Texture2D) -> GraphicEntity {
        let player: GraphicEntity = GraphicEntity::new(player_state, texture);
        player
    }

    pub fn update_map(&mut self, map_objects: Vec<Vec<Vec<Tile>>>) {
        self.s_world.map_objects = map_objects
    }

    fn update_zoom(&mut self) {
        let side_w: f32 = 200.0;
        let chat_h: f32 = 190.0;
        let cols = self.s_world.map_objects.first().map_or(1, |r| r.len()) as f32;
        let rows = self.s_world.map_objects.len().max(1) as f32;
        self.zoom = ((screen_width() - side_w) / (cols * self.s_world.tile_width))
            .min((screen_height() - chat_h) / (rows * self.s_world.tile_height))
            .max(1.5);
    }

    fn add_new_entities(&mut self) {
        let candidates = self
            .s_entities
            .npcs
            .iter()
            .chain(self.s_entities.players.iter());

        for state in candidates {
            if self
                .s_entities
                .entities
                .iter()
                .any(|e| e.id == String::from(state.id))
            {
                continue;
            }
            let texture = if character_type(&state.character) {
                self.s_entities.player_texture.clone()
            } else {
                self.s_entities.pnj_texture.clone()
            };
            let entity = Game::create_entity(state, texture);
            self.s_entities.entities.push(entity);
        }
    }

    fn display_game(&mut self) -> u8 {
        let Some(player) = self.s_entities.player() else {
            return CONTINUE;
        };
        if player.is_fighting {
            if let Some(fight) = &self.s_fight.fight_scene {
                draw_fight_scene(
                    fight,
                    self.s_world.tile_width,
                    self.s_world.tile_height,
                    &mut self.s_entities,
                    self.zoom,
                );
                self.draw_interaction_menu_fight();
                if is_key_pressed(KeyCode::Escape) {
                    return QUIT;
                }
            }
        } else {
            self.draw_dungeon();
            let map_width = self
                .s_world
                .map_objects
                .first()
                .map_or(0.0, |row| row.len() as f32)
                * self.s_world.tile_width
                * self.zoom;
            let map_height =
                self.s_world.map_objects.len() as f32 * self.s_world.tile_height * self.zoom;
            let hud_y = draw_hud(
                player,
                self.s_entities.players_connected,
                self.s_entities.players_in_room,
                self.zoom,
                map_width,
                map_height,
            );
            draw_logs(&self.s_chat.logs, self.zoom, map_width, hud_y);
            let running_dungeon = self.key_player_dungeon();
            if running_dungeon == BREAK {
                return running_dungeon;
            }
            self.draw_interaction_menu_dungon();
        }
        draw_chat(
            &mut self.s_chat.chats,
            self.s_chat.current_message.clone(),
            self.zoom,
        );
        CONTINUE
    }

    pub async fn run_game(&mut self) -> u8 {
        let mut tick = 0;
        self.send_command("STATUS");
        loop {
            tick = (tick + 1) % 30;
            self.update_zoom();
            clear_background(BACKGROUND_COLOR);
            let mut running = if self.handle_all_server_lines().is_err() {
                QUIT
            } else {
                CONTINUE
            };
            if running == CONTINUE {
                if self.loading_screen {
                    running = self.draw_loading_screen(tick);
                } else if self.paused {
                    match self.draw_pause_menu() {
                        QUIT => running = QUIT,
                        CONTINUE => self.paused = false,
                        _ => {}
                    }
                } else {
                    self.add_new_entities();
                    if self.display_game() == BREAK {
                        self.paused = true;
                    } else {
                        running = CONTINUE;
                    }
                }
            }
            if running == QUIT {
                self.send_command("QUIT");
                return QUIT;
            }
            next_frame().await;
        }
    }
}
