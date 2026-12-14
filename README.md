*This project has been created as part of the 42 curriculum by bclairot, pamuller, jsam.*

# T-A-P — The Answer Protocol MUD

## Contents

- [Description](#description)
- [Instructions](#instructions)
- [Building and Running](#building-and-running)
- [Architecture](#architecture)
- [Protocol Implementation](#protocol-implementation)
- [Combat System](#combat-system)
- [Quest System](#quest-system)
- [World Design](#world-design)
- [Server Logging](#server-logging)
- [Testing](#testing)
- [Group Contributions](#group-contributions)
- [Resources](#resources)
- [Appendix: room tile codes](#appendix-room-tile-codes)

## Description

T-A-P is a small multiplayer dungeon (a MUD) written in Rust. Players connect to a
shared server over TCP, walk between rooms, pick up and use items, talk to NPCs,
take quests, chat, form groups and fight enemies together in turn-based combat.

The server speaks **TAP (RFC 42TAP)**, a line-oriented text protocol: the client
sends commands such as `LOOK` or `MOVE north`, and the server answers with `OK ...`
or `ERR <code> <MESSAGE>` and pushes asynchronous `EVT ...` lines when the world
changes.

The repository contains three components:

- **Server**: holds the world state, applies commands and broadcasts events.
- **CLI client**: a terminal UI built with [ratatui](https://ratatui.rs), with a
  menu for every command, a log view and a combat screen.
- **GUI client**: a 2D top-down client built with [macroquad](https://macroquad.rs).
  Rooms are drawn from tiles, the player moves with the keyboard, and the
  client has an inventory, a quest journal and a combat screen.

## Instructions

Quick start, from the repository root (needs a Rust toolchain):

```sh
cp .example.env .env    # settings read by the server and both clients (see below)
cargo install-deps      # download dependencies
cargo run-server        # terminal 1: start the server on port 4242
cargo run-client        # terminal 2: terminal client
cargo run-client-gui    # terminal 3: graphical client
```

To play from several machines, put the IP address of the server machine (the
`10.x.x.x` address shown by `ip addr`) in `SERVER_ADDR` in the `.env` of each client
machine.

See [Building and Running](#building-and-running) for prerequisites and details.

## Building and Running

### Prerequisites

- Rust stable with Cargo (edition 2021; tested with Cargo 1.99 on Linux).
- For the GUI client on Debian/Ubuntu, the system libraries macroquad needs:

  ```sh
  sudo apt install pkg-config libx11-dev libxi-dev libgl1-mesa-dev libasound2-dev
  ```

### Build tool: Cargo

The project is a Cargo workspace with three crates (`shared`, `server`, `client`).
The project commands are Cargo aliases defined in [.cargo/config.toml](.cargo/config.toml):

| Command | Runs | Purpose |
| --- | --- | --- |
| `cargo install-deps` | `cargo fetch` | Download all dependencies |
| `cargo build --workspace` | | Compile every crate (`--release` for an optimized build) |
| `cargo run-server` | `cargo run -p server` | Start the server |
| `cargo run-client` | `cargo run -p client --bin cli` | Start the terminal client |
| `cargo run-client-gui` | `cargo run -p client --bin gui` | Start the graphical client |
| `cargo lint` | `cargo clippy --workspace --all-targets -- -D warnings` | Lint; any warning fails |
| `cargo clean` | | Remove build artifacts (`target/`) |

### Configuration: `.env`

The settings live in a `.env` file at the repository root, read by the server and by
both clients ([dotenvy](https://docs.rs/dotenvy)). The file is not tracked by git:
copy the template [.example.env](.example.env) and edit it.

```sh
SERVER_ADDR=10.0.0.1:4242
DEBUG=true
```

- **`SERVER_ADDR`**
  - **Server**: only the port is used. The server always listens on
    `0.0.0.0:<port>`, on every interface. If the port cannot be read, it logs a
    `WARN address_env_invalid` and falls back to `4242`.
  - **Clients**: connect to `SERVER_ADDR`. To play from another machine, put the
    server's IP address there (for example `SERVER_ADDR=10.8.1.14:4242`).
- **`DEBUG`** (server only): `true` also writes every log entry as JSON to
  `server.log` (see [Server Logging](#server-logging)). `false` keeps the terminal
  output only, so long sessions do not fill the disk. Any other value, or no value,
  counts as `false` and logs a `WARN debug_env_invalid`.
- Without a `.env` file, the clients connect to `127.0.0.1:4242`, the server listens
  on port `4242` and no `server.log` is written.

### Running the server

Run `cargo run-server` **from the repository root**: the world is loaded from the
relative path `server/config/world.yaml`, and `server.log` (with `DEBUG=true`) is
written in the current directory. The world is checked at load time (see
[World validation](#world-validation)); the server refuses to start if the file is
invalid.

### Running the CLI client

Run `cargo run-client`, type a username and press `Enter`.

**Command interface.** The CLI uses the second approach allowed by the subject: the
player picks an action in a menu and the client builds the RFC command. For example
`Take` lists the items of the room and sends `TAKE <item_id>` for the one you pick.
Only the username and chat messages are typed. A background thread reads the server
lines and passes them to the interface through a channel, so chat, presence and
fight events appear while you are choosing or typing. Replies and events are shown
in the log view.

| Key | Action |
| --- | --- |
| `←` / `→` | Choose an action (Look, Move, Chat, Take, Inventory, Talk, Attack, Status, Quest, Quests, Who, Group, Quit) |
| `Enter` | Run the action, or confirm the selection or text input |
| `↑` / `↓` | Scroll the log, move in a list, or move the cursor on the combat screen |
| `Esc` | Close the current list or input; otherwise ask to confirm quitting |

`Inventory` lists your items. Each item offers `Use` (consumables), `Equip` or
`Unequip` (equipment) and `Drop`. During a fight, the combat screen offers
`Attack` (standard attack or death glare), `Items` and `Flee`; `←` / `→` choose the
target and `Esc` goes back one step.

### Running the GUI client

Run `cargo run-client-gui`, enter a username and pick a character (the character is
sent with `CONNECT`, so other players see the same sprite).

| Key | Action |
| --- | --- |
| `W` `A` `S` `D` | Move while the key is held; two keys at once move diagonally. Reaching the edge of the room through an open door changes room |
| `T` | Talk to the NPCs within one tile |
| `Q` | Ask the NPCs within one tile for a quest, or hand in a quest you already have |
| `K` | Fight the NPCs within one tile |
| `G` | Pick up the items within one tile |
| `O` | Open or close the doors within one tile |
| `I` | Open or close the inventory (use, equip and drop items) |
| `J` | Open or close the quest journal |
| `Enter` | Type a chat message (room chat by default) |
| `Esc` | Close the journal or the inventory; otherwise open the pause menu (`Q` quits, `Enter` or `Esc` resumes). On the combat screen, `Esc` quits the client |

Standing within one tile of something also shows buttons to click with the mouse:
**Talk [T]**, **Ask Quest [Q]** and **Fight [K]** next to an NPC, **Take [G]** next
to an item, and a button next to a door. On the combat screen the buttons are
**Ready [R]**, **Attack [K]** (on the selected target) and **Flee [F]**, and the
inventory panel uses or equips items during your turn.

The HUD shows your HP, your room, the number of players in the room and the number
of players on the server. Chat messages, NPC answers and quest notifications appear
at the bottom left of the screen for 5 seconds.

Chat shortcuts in the GUI: `/GLOBAL msg`, `/ROOM msg`, `/GROUP msg`,
`/GROUP CREATE`, `/INVITE <player>`, `/JOIN <group>`, `/LEAVE`, `/ATTACK JOIN <player>`.

### Raw protocol

The server can be driven by hand with netcat:

```sh
nc localhost 4242
```

## Architecture

### Workspace layout

| Path | Role |
| --- | --- |
| [shared/src/protocol/](shared/src/protocol/) | Wire types used by both sides: `CommandValue` (`OK` replies), `ServerEvent` (`EVT` lines), `ProtocolError` (`ERR` codes) and the JSON views (`Room`, `ItemView`, `QuestView`, `Fight`...). Also has the client-side parsers and human-readable messages |
| [server/src/network/](server/src/network/) | TCP accept loop, per-client reader and writer threads, the game loop, the `username → sender` table (`ClientConnections`) and abuse detection (`abuse.rs`) |
| [server/src/protocol/](server/src/protocol/) | Decoder that turns a text line into a `Command` and checks its arguments |
| [server/src/game/](server/src/game/) | World state (`WorldData`), entities, items, fights, groups, YAML loader and world validation (`config_loader.rs`) |
| [server/src/game/world_data_cmd/](server/src/game/world_data_cmd/) | One file per command (`cmd_look.rs`, `cmd_attack.rs`...) |
| [server/src/game/handle_events.rs](server/src/game/handle_events.rs) | Chooses which players receive each event |
| [server/src/utils/](server/src/utils/) | Logger (`logger.rs`), mutex helper, tile codes of the room maps (`utiles_assets.rs`) |
| [server/config/world.yaml](server/config/world.yaml) | The world: rooms, items, NPCs, quests |
| [client/src/net.rs](client/src/net.rs) | Client connection, greeting check, background reader thread |
| [client/src/bin/cli/](client/src/bin/cli/) / [client/src/bin/gui/](client/src/bin/gui/) | The two clients |

Both clients and the server share the `shared` crate, so every response, event and
error code is encoded and parsed in one place.

### Concurrency model: one game thread, two threads per client

```
client ──TCP──▶ reader thread ──Command──┐
client ──TCP──▶ reader thread ──Command──┤   one mpsc channel
                                         ▼
                          game loop thread (60 Hz tick)
                          WorldData::handle_command
                          + GUI player movement
                                         │  replies and events, as text lines
                     ┌───────────────────┴───────────────────┐
                     ▼            one mpsc channel per client ▼
client ◀──TCP── writer thread                        writer thread ──TCP──▶ client
```

- **Accept loop** (main thread): accepts TCP connections, refuses an IP that connects
  too often (see [Abuse detection](#abuse-detection)) and starts one handler per client.
- **Reader thread** (one per client): reads raw bytes up to `\n`, at most 1024 bytes
  per line, then checks UTF-8, the command rate, decodes the line (command names are
  case-insensitive), checks the session state (`203 NOT_CONNECTED` before `CONNECT`,
  `202 ALREADY_CONNECTED` after it) and puts the `Command` on the game loop's channel.
- **Game loop thread** (one): on a fixed 60 Hz tick it takes all pending commands,
  runs them on `WorldData` in order, sends the reply to the sender and sends each event
  to the players who should receive it. Each tick also moves the GUI players who are
  walking (`TRY_MOVE START`) at 5 tiles per second. If the loop falls behind, it
  catches up with at most 5 movement steps and logs `WARN tick_late`.
- **Writer thread** (one per client): owns the write half of the socket and writes
  every string it receives. Two internal messages never reach the wire:
  `CLIENT CONNECT <name>` marks the session as authenticated, and `CLIENT QUIT`
  stops the reader.

**Why.** Only the game loop changes the world, so two commands never interleave: no
half-applied moves, no item taken twice, and no lock ordering to get right. Commands
run in arrival order, which keeps fights deterministic. The cost is two threads per
client, which is fine for a MUD with tens of players. The fixed 60 Hz tick keeps
latency under about 16 ms, and it lets the server move GUI players itself: the client
only sends `TRY_MOVE START <dir>` when a key goes down and `TRY_MOVE STOP` when it goes
up, and the server checks walls on every step. A client cannot move faster or through
walls by sending more commands.

### Dispatcher instead of inline handling

`WorldData` keeps a table `HashMap<CommandType, fn(&mut WorldData, &mut Command) -> Result<(CommandValue, Option<Vec<ServerEvent>>), ProtocolError>>`.
Each handler lives in its own file and **returns** its reply and the events it caused
instead of writing to sockets. The game loop turns them into text, and
`WorldData::encode_event` decides who receives each event (the room, the group, the
fight, a single player...).

**Why.** Game rules, the wire format and routing are kept apart. A handler can be
read (and tested) without any network code. Adding a command takes a decoder entry,
a table entry and one file. All routing rules sit in a single `match`.

### Sessions and disconnects

Before `CONNECT` succeeds, a session is registered under a temporary UUID. When it
succeeds, the game loop moves the session's sender to the username. If a connected
client closes the socket or a read fails without having sent `QUIT`, its reader thread
sends a synthetic `QUIT` to the game loop. The player then leaves their fight and
group and is removed from the world. The `EVT ROOM PRESENCE LEAVE` and
`EVT UPDATE room` recipients are computed after the removal, so the departed player
is never listed in them.

## Protocol Implementation

The server follows RFC 42TAP: TCP, UTF-8, one message per line ending in `\n`,
`OK hello proto=1` on connection, case-insensitive command names, and `OK` / `ERR` /
`EVT` lines. The choices and deviations are listed below.

### Identifiers

- **Players** are addressed by username.
- **NPCs** are addressed by their **runtime UUID**, returned by `LOOK` (RFC §8.3
  allows canonical IDs). Two NPCs of the same type, such as the three zombies of the
  graveyard, would otherwise be ambiguous.
- **Items** are addressed by their **UUID** or, for `TAKE` and `DROP`, by their exact
  display name. Multi-word names work (`DROP Rotten Flesh`); the name match is
  case-sensitive. `USE` takes the UUID. Both clients always send UUIDs.

### Responses that differ from the RFC

| Command | Our reply | Reason |
| --- | --- | --- |
| `CONNECT <name> [<character>]` | `OK connected` | As in the RFC. The optional second argument is the sprite chosen in the GUI, as a JSON string (for example `"PnjVampire"`); without it the player gets a default sprite |
| `LOOK` | `OK {"id","name","description","exits","players","items","npcs","walls","players_in_fight","npc_descriptions"}`, a flat room object | Same shape as `EVT UPDATE room=`, so both clients use one parser. `exits` maps each direction to a room UUID. The GUI needs tiles, coordinates and NPC stats to draw the room |
| `MOVE <north\|south\|east\|west>` | `OK room=<room_id>` | As in the RFC. Directions are lowercase, and the room id is the UUID used in `exits` |
| `INVENTORY` | `OK {"size":10,"items":[ItemView...]}` | Clients need names, types and stat changes, not just ids |
| `TALK <npc_id>` | `OK ["<npc name>","<line>"]` | The client can show who is speaking. Lines rotate separately for each player |
| `STATUS` | `OK {"stats":{"hp","hp_max","attack","defense","speed"},"status":"healthy\|combat"}` | Exposes every stat used by combat |
| `QUEST <npc_id>` | `OK Quest <quest name> is added to your quest journal`, then `EVT UPDATE quests=` | The full quest arrives in the event. On a quest you already have, `QUEST` tries to complete it, like `QUEST COMPLETE` (see [Quest System](#quest-system)) |
| `QUESTS` | `OK {"current_quests":[["<name>","<description>","<giver>"], ...],"old_quests":[...]}` | Active quests in `current_quests`, completed ones in `old_quests` |
| `ATTACK ...` | See [Combat System](#combat-system) | The RFC leaves combat open |
| `GROUP CREATE` | `OK group=<creator username>` | The group is named after its leader |

### Additional commands

| Command | Purpose |
| --- | --- |
| `ATTACK JOIN <player>`, `ATTACK READY`, `ATTACK UNREADY`, `ATTACK TARGET <npc_id> [punch\|death_glare]`, `ATTACK FLEE` | Combat, see [Combat System](#combat-system) |
| `USE CONSUM <item_id> <target>` | Drink or eat a consumable, on yourself or on a player or NPC in the room. Reply `OK USE CONSUM <item_id>`, then `EVT UPDATE state=` for you and the target, `EVT UPDATE inventory=` and `EVT ITEM USED` |
| `USE EQUIP <item_id> <your name>` | Equip the item, or unequip it if it is already equipped. Only on yourself. Reply `OK USE EQUIP <item_id>`, then `EVT UPDATE state=` for you and `EVT UPDATE equipement=` for the other players in the room |
| `QUEST COMPLETE <npc_id>` | Hand in a quest to its giver. Reply `OK ["<npc name>","<message>"]`, see [Quest System](#quest-system) |
| `OPEN <x> <y>` | GUI: open or close the door at column `x`, row `y` of the room grid. Reply `OK opened`, then `EVT UPDATE room=` |
| `TRY_MOVE START <N\|S\|E\|W\|NE\|NW\|SE\|SW>` | GUI: start walking in that direction. Reply `OK TRY_MOVE START`. The server then moves the player on every tick until a wall or `TRY_MOVE STOP` |
| `TRY_MOVE STOP` | GUI: stop walking. Reply `OK TRY_MOVE STOP` |

### Additional events

| Event | Sent to | When |
| --- | --- | --- |
| `EVT UPDATE room=<json>` | Players in the room | Connect, move, take, drop, door opened, fight start, join and end, respawn, quit |
| `EVT UPDATE inventory=<json>` | The owner | Take, drop, use, loot, quest handed in |
| `EVT UPDATE quests=<json>` | The player | Quest accepted, quest handed in |
| `EVT UPDATE fight=<json>` | Players in the fight | After every fight action |
| `EVT UPDATE state=<json>` | The player (and the target of a consumable) | After `STATUS` or `USE` |
| `EVT UPDATE equipement=<json>` | Other players in the room | An item was equipped or unequipped |
| `EVT UPDATE_MOVEMENT <json>` | Players in the room | GUI movement: `TRY_MOVE START`/`STOP` and every tick while a player walks (name, coordinates, facing, still moving or not) |
| `EVT FIGHT INIT <player>` | Other players in the room | A fight was created and can be joined |
| `EVT FIGHT JOIN <player>` | Players already in the fight | Someone joined |
| `EVT FIGHT LOG <json>` | Players in the fight | Each hit, effect, effect tick, item use, death, flee |
| `EVT FIGHT REWARD <json>` | Each player in the fight | End of the fight: win or loss, loot |
| `EVT PLAYER RESPAWN <json>` | The dead player | Respawn in the starting room |
| `EVT ITEM USED <json>` | The player | Item used outside a fight |
| `EVT GROUP INVITED <player>` | Group members | A member invited someone |
| `EVT GROUP LEADER <group>` | Group members | The leader left and another member took over |

The RFC events `ROOM PRESENCE ENTER/LEAVE`, `ROOM/GLOBAL/GROUP CHAT` and
`GROUP INVITE/JOIN/LEAVE` are implemented with the RFC format.

### Error codes

Every error reply uses the RFC format `ERR <3 digits> <MESSAGE>`, and every code from
RFC section 8.2 keeps its meaning. The RFC does not cover malformed commands, the
connection state, every group failure, combat or item use, so we added the codes below.

They stay in the RFC families so that the recovery rule of section 7.3 still holds:
2xx for connection, 4xx for non-fatal errors, 9xx for system errors. As in the RFC,
one code can carry several messages. We left 5xx unused because our client reports 500
for a server line it cannot read.

| Code | Message | When |
| --- | --- | --- |
| 202 | `ALREADY_CONNECTED` | `CONNECT` on a session that is already authenticated |
| 203 | `NOT_CONNECTED` | Any command other than `CONNECT` before authentication |
| 400 | `INVALID_COMMAND` | Unknown command, empty line, unknown `GROUP` subcommand |
| 400 | `INVALID_ARGUMENTS` | Wrong number of arguments, unknown `CHAT` scope, `MOVE` with a word that is not a direction |
| 400 | `INVALID_UTF8` | The line is not valid UTF-8 (the connection stays open) |
| 400 | `LINE_TOO_LONG` | The line is longer than 1024 bytes. The rest of the line is skipped and the connection stays open |
| 403 | `NOT_INVITED` | `GROUP JOIN` without an invitation |
| 404 | `PLAYER_NOT_FOUND` | `GROUP INVITE` on a player who is not connected; `ATTACK JOIN` on a player who is not in your room |
| 404 | `GROUP_NOT_FOUND` | `GROUP JOIN` on a group that does not exist |
| 407 | `TARGET_NOT_IN_FIGHT` | `ATTACK READY`, `UNREADY`, `TARGET` or `FLEE` while you are not in a fight; `ATTACK JOIN` on a player who is not fighting |
| 408 | `ALREADY_IN_FIGHT` | `ATTACK <npc_id>` or `ATTACK JOIN` while already fighting |
| 408 | `NPC_ALREADY_IN_FIGHT` | `ATTACK` on an NPC fighting someone else; use `ATTACK JOIN <player>` |
| 409 | `NOT_YOUR_TURN` | `ATTACK TARGET`, `ATTACK FLEE` or `USE` during another fighter's turn |
| 410 | `FIGHT_ALREADY_STARTED` | `ATTACK READY`, `UNREADY` or `JOIN` once the fight is running |
| 411 | `FIGHT_NOT_STARTED` | `ATTACK TARGET`, `ATTACK FLEE` or `USE` before the fight starts |
| 412 | `TARGET_NOT_FOUND` | `ATTACK TARGET` on a fighter who is not, or no longer, in your fight; `USE` on a target that is not in the room, or not in your fight |
| 414 | `ITEM_IN_USE` | `DROP` on an equipped item |
| 415 | `INVALID_TARGET` | `USE EQUIP` on someone else |
| 416 | `LOCATION_NOT_FOUND` | The player's room cannot be found (`TAKE`, `DROP`, movement). Should never happen with a valid world |
| 902 | `INTERNAL_ERROR` | Server-side inconsistency; details are kept in the server logs |

Three more codes are defined in the shared error enum but not sent at the moment:
`407 NOT_IN_FIGHT`, `412 NPC_NOT_OPPONENT` and `413 ITEM_NOT_USABLE` (the decoder
already rejects an unknown `USE` kind with `400 INVALID_ARGUMENTS`).

### Other choices

- `QUEST` on a quest the player has already completed answers `406 NO_QUEST_AVAILABLE`:
  the NPC has nothing new to offer.
- `OPEN` with coordinates that are not numbers or are outside the room answers
  `400 INVALID_ARGUMENTS`.
- `ATTACK` on a dead NPC answers `404 NPC_NOT_FOUND`.
- `900 CONNECTION_FAILED` is sent when the session cannot be set up after the TCP
  accept, and `901 SEND_FAILED` when the greeting cannot be encoded.

## Combat System

Combat is turn-based and team-based: the **red** team holds the players and the
**blue** team the NPCs. A fight belongs to one room and is stored in
[struct_fight_private.rs](server/src/game/struct_fight_private.rs). The commands are in
[cmd_attack.rs](server/src/game/world_data_cmd/cmd_attack.rs).

### Lifecycle

1. **Start.** `ATTACK <npc_id>` on a hostile NPC in your room creates a fight in the
   `WAITING4START` state. The reply is the fight as JSON. The other players in the room
   receive `EVT FIGHT INIT <you>`.
2. **Join.** Players in the same room can join with `ATTACK JOIN <player>` while the
   fight is waiting. They are placed on that player's team.
3. **Ready check.** Each player sends `ATTACK READY` (`ATTACK UNREADY` cancels it). The
   fight starts as soon as every human fighter is ready. NPCs do not need to be ready.
4. **Turns.** The turn order is computed once (see below). On their turn, a player
   chooses one action. NPC turns are played by the server right away, so a reply already
   includes everything that happened up to the next player's turn.
5. **End.** A team loses when none of its members are left in the turn order (dead or
   fled). The status becomes `REDWIN` or `BLUEWIN`, and each player of the fight
   receives `EVT FIGHT REWARD` (win or loss).

After every action, all players in the fight receive `EVT FIGHT LOG` entries (shown
by the clients as "Zombie hits alice for 10 damage.") and `EVT UPDATE fight`.

### Actions on your turn

| Command | Effect |
| --- | --- |
| `ATTACK TARGET <npc_id>` or `... punch` | Hit the target for the damage given by the formula below |
| `ATTACK TARGET <npc_id> death_glare` | No damage. The target gets **−10 defense for 3 turns** |
| `USE CONSUM <item_id> <target>` / `USE EQUIP <item_id> <your name>` | Use a consumable on yourself or another fighter, or equip or unequip an item on yourself. Consumables with an effect (for example *Rotten Flesh*: poison, −5 HP per turn for 5 turns) apply it as a fight effect |
| `ATTACK FLEE` | **50% chance** to leave the fight. A failed attempt still uses up your turn |

There is no `DEFEND` command. `death_glare` and items with effects play the
tactical role instead. The CLI offers both attacks; the GUI's **Attack** button
sends a punch.

### Damage formula

```
damage = max(1, attack × 20 / (10 + defense))
```

`attack` and `defense` are the **effective** stats: the base stat plus every active
effect on that stat, with a minimum of 0. Every entity starts with attack 10,
defense 10 and speed 10, so a basic hit deals 10 damage. Against a death-glared target
(defense 0), the same hit deals 20.

**Why.** Defense has diminishing returns and can never divide by zero. The minimum of
1 means every fight ends. With round numbers, the effect of a debuff is easy to see.

### Initiative order

Fighters are sorted by **speed, highest first**. On a tie, **players go before NPCs**.
The order is fixed when the fight starts, and dead or fled fighters are removed from it.
Each full round increases `turn_nb`.

**Why.** The order is predictable and visible in `EVT UPDATE fight`. Players get the
first move against equally fast enemies, which makes up for the NPCs' instant turns.

### Effects

At the end of each fighter's turn, their HP-over-time effects are applied (one
`EVT FIGHT LOG` per tick), then every effect on them loses one turn, and an effect that
reaches 0 is removed. Applying an effect that the target already has restarts it
instead of stacking.

Effects only exist inside a fight. Outside a fight, a consumable only applies its
direct stat changes (for example +20 HP for a potion), so *Rotten Flesh* has no effect
there. A consumable never brings HP below 1 or above the maximum; only hits and effect
ticks can kill.

### NPC behaviour

On its turn, an NPC attacks the opponent that comes first in the turn order. When
every fighter has the same speed, this is the player who started the fight while they
are still in it. This is simple and predictable: the player who starts a fight also
takes the hits for the group.

### Death, respawn and rewards

- **Player death**: a player at 0 HP leaves the turn order but stays in their team
  until the fight ends. They then respawn in the starting room (the Laboratory) with
  **half of their max HP** (`EVT PLAYER RESPAWN`). The subject requires a respawn
  instead of permanent death.
- **NPC death**: the NPC is removed from the room. It comes back with full HP the next
  time a player enters the room while no other player is in it, so a room is never
  refilled under the eyes of the players who cleared it.
- **Loot**: each player on the winning team, dead or alive, receives **their own
  copy** of the inventory of every defeated NPC, as defined in `world.yaml` (for
  example 2 Garlic or 5 Rotten Flesh for the zombies, underweare for Benoits the orc).
  Groups are not penalised for fighting together.
- **Kills**: each player on the winning team also gets the defeated NPCs counted as
  kills, which completes "kill" quests (see [Quest System](#quest-system)).
- **Disconnect**: a player who disconnects leaves the fight as if they had fled. A
  fight with no human left is discarded.

## Quest System

Quests are defined in [world.yaml](server/config/world.yaml) and linked to an NPC
through its `quest` field. There are two kinds of quest: **Harvest** (bring items)
and **Kill** (defeat NPCs).

```yaml
quests:
  bring_garlic:
    name: "Bring some garlic"
    description: "He Wants to try it !"
    quest_type: !Harvest        # or !Kill, with a `kill:` list of NPC keys
      harvest:
       - name: "garlic"         # item key
         qtt: 1
    sucess:
      rewards:
        - name: "sword"         # item key
          qtt: 1
npcs:
  vampire:
    name: "Vlad"
    quest: "bring_garlic"
```

### Progression

- **Accept**: `QUEST <npc_id>`. The NPC must be in your room. The quest is added to
  your active quests and `EVT UPDATE quests=` sends the full journal (objective and
  rewards) to your client (`J` in the GUI). The server answers
  `406 NO_QUEST_AVAILABLE` if the NPC has no quest or if you already completed it.
- **List**: `QUESTS` returns your active and completed quests with the name of their
  giver.
- **Quest items** (`item_type: !Special`): `TAKE` gives you a copy and leaves the
  original in the room, so every player can get one.
- **Chains**: a reward can be the objective of another quest. Michel's Garlic Soup is
  what the prisoner asks for, so "Bring food" can only be done after
  "Bring eatable things".

### Completion and rewards

A quest is handed in to its giver, in the giver's room, with `QUEST COMPLETE <npc_id>`.
Sending `QUEST <npc_id>` again on a quest you already have does the same, so the CLI
"Quest" action and the GUI `Q` key both accept and hand in quests.

- **Harvest**: the server counts the matching items in your inventory.
- **Kill**: the server counts your kills of that NPC type. A kill is counted for every
  player on the winning team at the end of a fight, from the start of the session,
  even before the quest was accepted.

The reply is the giver's answer, in the same shape as `TALK`:

| Situation | Reply |
| --- | --- |
| Objective reached | `OK ["<npc>","Quest completed! Reward: <items>"]` |
| Items missing | `OK ["<npc>","You have to find one garlic"]` or `"You need to find 3 more tile"` |
| Kills missing | `OK ["<npc>","You have to slain orc"]` or `"You need to kill 2 more zombie"` |
| You do not have this quest | `OK ["<npc>","You don't have this quest !"]` |

On success, the items of a Harvest quest are removed from your inventory, you get one
copy of each item listed in `sucess.rewards` (the `qtt` of a reward is not used yet),
and the quest moves to your completed quests. The server always follows the reply with
`EVT UPDATE inventory=` and `EVT UPDATE quests=` (your remaining active quests).

### Quests in the world

| Quest | Giver (room) | Objective | Reward |
| --- | --- | --- | --- |
| Bring some garlic | Vlad (Graveyard) | Bring 1 Garlic (loot of one of the zombies) | sword |
| Bring eatable things | Michel, the cook (Dinner Room) | Bring 1 Garlic and 5 Rotten Flesh (zombie loot) | Garlic Soup |
| Bring food | The prisoner (Jail) | Bring 1 Garlic Soup (reward of "Bring eatable things") | potion |
| Bring some clothes | Rodolph (Throne) | Bring 1 underweare (loot of Benoits) | gold |
| Kill the orc | The Keeper (guards' hall) | Defeat Benoits the orc (basement) | chest armor, potion |
| For those who came before | Basher (basement) | Defeat Basher himself (300 HP) | Tile |
| Discover the truth | The Man Who Knows (Bridge) | Bring 10 Tiles | helmet, potion |
| A lost fight | The Man Who Creates (Laboratory) | Defeat him (2 147 483 647 HP) | Stone of creation |

## World Design

### Layout

The world has 9 rooms. Each box shows the room name and its key in `world.yaml`.

```
                   ┌──────────────┐   ┌──────────────┐   ┌──────────────┐
         spawn ──▶ │  Laboratory  │───│ guards' hall │───│     Jail     │
                   │    start     │   │    armor     │   │     jail     │
                   └───────┬──────┘   └───────┬──────┘   └───────┬──────┘
                           │                  │                  │
┌──────────────┐   ┌───────┴──────┐   ┌───────┴──────┐   ┌───────┴──────┐
│    Bridge    │───│    Garden    │───│    Throne    │   │   basement   │
│    bridge    │   │    garden    │   │    throne    │   │   basement   │
└──────────────┘   └───────┬──────┘   └───────┬──────┘   └───────┬──────┘
                           │                  │                  │
                   ┌───────┴──────┐   ┌───────┴──────┐           │
                   │  Graveyard   │   │ Dinner Room  │           │
                   │  graveyard   │   │ dinner_room  │           │
                   └───────┬──────┘   └──────────────┘           │
                           │                                     │
                           └─────────────────────────────────────┘
```

The bottom link is the graveyard's `east` exit and the basement's `west` exit. It
closes the loop **Garden → Throne → guards' hall → Jail → basement → Graveyard →
Garden**, so the whole world can be walked as a circuit. The Laboratory, the Bridge and
the Dinner Room are optional branches off that loop.

| Room (key) | NPCs | Items on the floor |
| --- | --- | --- |
| Laboratory (`start`) | The Man Who Creates (enemy), Death | potion |
| Garden (`garden`) | Bob (priest) | — |
| Graveyard (`graveyard`) | 3 Zombies (enemies), Vlad | — |
| Bridge (`bridge`) | The Man Who Knows, soul | — |
| Throne (`throne`) | Jamy and Philou (soldiers), Rodolph | — |
| guards' hall (`armor`) | The Keeper | — |
| Jail (`jail`) | the prisoner | — |
| basement (`basement`) | Benoits (orc, enemy), Basher (enemy) | axe |
| Dinner Room (`dinner_room`) | Michel (cook), cat | — |

Players spawn in the Laboratory with 100 HP and 10 attack, defense and speed. The
positions of NPCs and items inside a room are set in `world.yaml` (`spawns` and
`items`, with `x`, `y` and an optional `flip` for the sprite). NPCs get their HP from
`world.yaml`, an optional `speed` (10 by default), and 10 attack and defense.

### World validation

The world is checked when the server starts. It refuses to start, with an
`ERROR nok_parsing_validation` log, if:

- there is no room with the key `start`;
- a room spawns an NPC type that is not defined;
- an exit leads to a room that does not exist, or is not matched by the opposite
  exit of the other room (exits are always two-way);
- an NPC's `quest` is not defined;
- a quest needs an item or an NPC that is not defined;
- a quest item (`!Special`) refers to a quest that is not defined;
- a room `seed` uses an unknown tile code.

### NPCs and roles

| NPC (key) | Room | Role | HP | Loot |
| --- | --- | --- | --- | --- |
| The Man Who Creates (`creator`) | Laboratory | Enemy and quest giver | 2 147 483 647 | — |
| Death (`death`) | Laboratory | Dialogue | 1 | — |
| Bob (`priest`) | Garden | Dialogue | 50 | — |
| Zombie (`zombie`) | Graveyard | Enemy | 10 | 2 Garlic |
| Zombie (`zombie1`) | Graveyard | Enemy | 10 | 5 Rotten Flesh |
| Zombie (`zombie2`) | Graveyard | Enemy | 10 | 1 Rotten Flesh |
| Vlad (`vampire`) | Graveyard | Quest giver | 500 | — |
| The Man Who Knows (`old_man`) | Bridge | Quest giver | 2 147 483 647 | — |
| soul (`skull`) | Bridge | Dialogue | 1 | — |
| Jamy (`soldier1`), Philou (`soldier2`) | Throne | Dialogue | 125 | — |
| Rodolph (`nacked_man`) | Throne | Quest giver | 5 | — |
| The Keeper (`knight`) | guards' hall | Quest giver | 125 | — |
| `*&($#*())` (`prisoner`) | Jail | Quest giver | 25 | — |
| Benoits (`orc`) | basement | Enemy | 100 | underweare |
| Basher (`rock`) | basement | Enemy and quest giver | 300 | — |
| Michel (`chief`) | Dinner Room | Quest giver | 1 | — |
| cat (`cat`) | Dinner Room | Dialogue | 5 | — |

Also defined but not placed yet: Shop Keeper (`merchant`). Most NPCs have dialogue
lines that rotate on each `TALK`. Only enemies can be attacked; the others answer
`405 NPC_NOT_HOSTILE`.

### Items

| Item (key) | Type | Effect | Found |
| --- | --- | --- | --- |
| Frothy Ale (`ale`) | Consumable (2 uses) | +50 HP | not placed yet (Shop Keeper's stock) |
| potion (`potion`) | Consumable (100 uses) | +20 HP | Laboratory, quest rewards |
| Rotten Flesh (`rotten_flesh`) | Consumable (100 uses) | In a fight, poison: −5 HP per turn for 5 turns | zombie loot |
| axe (`axe`) | Equipment (weapon) | +10 attack | basement |
| sword (`sword`) | Equipment (weapon) | +50 attack | reward of "Bring some garlic" |
| shield (`shield`) | Equipment (weapon) | +5 attack, +5 defense | not placed yet |
| helmet (`helmet`) | Equipment (head) | +5 defense | reward of "Discover the truth" |
| chest (`chest`) | Equipment (chest) | +8 defense | reward of "Kill the orc" |
| gloves (`gloves`) | Equipment (arms) | +2 defense | not placed yet |
| boots (`boots`) | Equipment (legs) | +1 defense | not placed yet |
| underweare (`underweare`) | Equipment (legs) | −10 defense | Benoits loot |
| gold (`gold`) | Currency | — | reward of "Bring some clothes" |
| Garlic (`garlic`) | Quest item | — | zombie loot |
| Garlic Soup (`garlic_soup`) | Quest item | — | reward of "Bring eatable things" |
| Tile (`tile`) | Quest item | — | reward of "For those who came before" |
| Stone of creation (`stone_of_creation`) | Quest item | — | reward of "A lost fight" |
| The stone of reality (`Secret`) | Quest item | — | not placed yet |

Items are unique instances (RFC §8.1): `TAKE` removes the item from the room and
`DROP` puts it back, where every player can see and take it. Every item placed in a
room, every loot item and every quest-item copy gets a fresh id.

### Editing rooms

Each room has a `seed`: a grid where every row is a string of space-separated cells.
A cell can stack several codes separated by commas (for example `F1,T`). The `exits`
of a room map a direction (`north`, `south`, `east`, `west`) to the key of another
room.

Walls, closed doors, tables, beds, jail bars, dirty water and `.` (void) block
movement. In the GUI, reaching the outer row or column of the grid (through an open
door) sends `MOVE` in that direction. The tile codes are listed in the
[appendix](#appendix-room-tile-codes).

## Server Logging

Every log entry is written by [server/src/utils/logger.rs](server/src/utils/logger.rs):

- **Terminal**, always: one readable line, `date [time] LEVEL event key=value ...`, in
  color. INFO goes to **stdout**, WARN and ERROR go to **stderr**. Long values are cut
  at 200 characters.
- **File**, with `DEBUG=true` in `.env`: one JSON object per line (JSON Lines),
  appended to `server.log` in the directory the server runs from. Every entry has `ts`
  (timestamp with milliseconds), `level` (`INFO`, `WARN` or `ERROR`) and `event`, plus
  the fields of that event:

  ```json
  {"ts":"03/12/2026 [12:44:35.983]","level":"INFO","event":"client_connected","addr":"127.0.0.1:59866"}
  ```

### What is logged

| Category | Events |
| --- | --- |
| Server | `server_started`, `ok_parsing_validation` (INFO); `address_env_invalid`, `debug_env_invalid`, `tick_late` (WARN); `nok_parsing_validation`, `server_stopped`, `accept_error`, `mutex_poisoned` (ERROR) |
| Connections | `client_connected`, `client_disconnected` with the reason and the session length (INFO); `read_error`, `write_error` (WARN); `client_handler_error` (ERROR) |
| Commands and replies | `command_received` with the player, the command and its parameters, `response_sent`, `event_sent` with its recipients (INFO); `invalid_command`, `line_too_long`, `event_not_sent` (WARN); `error_sent` (WARN, or ERROR for `9xx` codes, with the internal detail); `response_not_sent`, `error_not_delivered` (ERROR) |
| World changes | `player_moved`, `item_taken`, `item_dropped`, `item_used`, `tile_opened`, `npc_talk`, `npc_died`, `npc_respawned`, `player_respawned` (INFO) |
| Combat | `fight_started`, `fight_joined`, `combat_action`, `fight_ended`, `fight_reward`, `fight_abandoned` (INFO) |
| Quests | `quest_accepted`, `quest_completed` (INFO) |
| Abuse | `command_flood`, `rapid_connections` (WARN) |

The GUI movement steps sent on every tick are not logged, so they do not flood the
file. `TRY_MOVE START` and `STOP` are logged like any other command.

### Abuse detection

The limits are constants in [server/src/network/abuse.rs](server/src/network/abuse.rs).

| Abuse | Limit | What the server does |
| --- | --- | --- |
| Command flooding | More than 20 lines from one client within the same second | Drops the extra lines without a reply and logs one `WARN command_flood` per second. The connection stays open |
| Rapid connections | More than 3 connections from one IP within 5 seconds | Closes the extra connections at once and logs `WARN rapid_connections` |
| Long lines | More than 1024 bytes before `\n` | Answers `ERR 400 LINE_TOO_LONG`, skips the rest of the line and logs `WARN line_too_long` |

### Reading the log file

With `DEBUG=true`:

```sh
tail -f server.log                                          # follow the log live
grep -E '"level":"(WARN|ERROR)"' server.log                 # problems only
grep -E '"event":"(command_flood|rapid_connections)"' server.log
grep '"event":"client_connected"' server.log \
  | grep -o '"addr":"[0-9.]*' | sort | uniq -c | sort -rn    # connections per IP
```

## Testing

There are no automated tests yet: `cargo test` builds the workspace but runs nothing.
Everything below is tested by hand with several clients. `nc` sessions show the raw
protocol, the CLI and GUI clients show what players see, and the server output (and
`server.log` with `DEBUG=true`) shows what the server did.

### Multiplayer

Start the server, then connect three clients (for example the CLI, the GUI and `nc`)
with different usernames:

- `CONNECT` with a name already in use → `ERR 201 NAME_IN_USE`.
- `WHO` → `OK players=3`.
- Move one player between rooms: the others receive `EVT ROOM PRESENCE ENTER/LEAVE`
  and `EVT UPDATE room`.
- Walk with the GUI: the other GUI players in the room see the sprite move
  (`EVT UPDATE_MOVEMENT`), and walls and closed doors stop it.
- `CHAT ROOM hi`, `CHAT GLOBAL hi`, `CHAT GROUP hi`: check who receives each one.
- `GROUP CREATE`, `GROUP INVITE <p>`, `GROUP JOIN <group>`, `GROUP LEAVE`, and
  disconnecting the leader (`EVT GROUP LEADER`).
- Kill a client (Ctrl-C): the others see it leave, and the server keeps running.

Robustness checks with `nc` (`-w 1` closes the connection after one idle second; the
first line of each answer is the greeting `OK hello proto=1`). Wait 5 seconds between
two commands, or the connection limit closes them:

```sh
printf 'LOOK\n' | nc -w 1 localhost 4242                    # ERR 203 NOT_CONNECTED
printf '\xff\xfe\n' | nc -w 1 localhost 4242                # ERR 400 INVALID_UTF8
{ head -c 2000 /dev/zero | tr '\0' a; echo; } | nc -w 1 localhost 4242   # ERR 400 LINE_TOO_LONG
yes WHO | head -n 50 | nc -w 1 localhost 4242               # 20 replies, then WARN command_flood
for i in 1 2 3 4 5; do nc -w 1 localhost 4242 < /dev/null; done   # 4th and 5th closed, WARN rapid_connections
```

### Items

Two players, `alice` and `bob`, in the Laboratory:

```
alice> LOOK                         (the potion is listed in "items")
alice> TAKE potion                  OK taken=<potion_id>    (bob: EVT UPDATE room=… without the potion)
alice> TAKE <potion_id>             ERR 404 ITEM_NOT_FOUND
bob  > TAKE potion                  ERR 404 ITEM_NOT_FOUND
alice> DROP potion                  OK dropped=<potion_id>  (bob: EVT UPDATE room=… with the potion)
bob  > TAKE <potion_id>             OK taken=<potion_id>
```

Multi-word names work the same way, for example `DROP Rotten Flesh` after looting a
zombie.

### Combat

Two players, `alice` and `bob`, both send `MOVE south` twice (Laboratory → Garden →
Graveyard). `alice` sends `LOOK` to get the ids of the three zombies:

```
alice> ATTACK <zombie_id>          OK {"id":"…","turn_nb":1,"player_turn":null,…}
bob   <                            EVT FIGHT INIT alice
bob  > ATTACK JOIN alice           OK {…}            (alice: EVT FIGHT JOIN bob)
alice> ATTACK READY
bob  > ATTACK READY                fight starts, "player_turn":"alice"
alice> ATTACK TARGET <zombie_id>   OK {"attacker_hp":100,"target_hp":0,"damage":10,"status":"victory"}
both  <                            EVT FIGHT LOG {"actor":"alice","action":{"Hit":{"target":"Zombie","damage":10}}}
                                   EVT FIGHT LOG {"actor":"Zombie","action":"Death"}
                                   EVT UPDATE fight=…
                                   EVT UPDATE inventory=… (the zombie's loot)
                                   EVT FIGHT REWARD {"player_name":"alice","result":"Win","reward":["Garlic","Garlic"],…}
```

The rewards depend on the zombie: one drops 2 Garlic, the other two drop Rotten Flesh.

Also check: `ATTACK TARGET` out of turn (`409`), `ATTACK FLEE` (both outcomes),
`death_glare` followed by a punch (20 damage), a player dying against Basher in the
basement (300 HP) (`EVT PLAYER RESPAWN`, half HP, back in the Laboratory), a
disconnect during a fight, and the dead zombie coming back when a player enters the
empty Graveyard again.

### Quests

Vlad, in the Graveyard, wants 1 Garlic, which one of the zombies drops:

```
alice> MOVE south
alice> MOVE south
alice> LOOK                         (Vlad's id and the zombies' ids)
alice> QUEST <vlad_id>              OK Quest Bring some garlic is added to your quest journal
                                    EVT UPDATE quests={…"name":"Bring some garlic"…}
alice> QUESTS                       OK {"current_quests":[["Bring some garlic","He Wants to try it !","Vlad"]],"old_quests":[]}
alice> QUEST COMPLETE <vlad_id>     OK ["Vlad","You have to find one garlic"]
       (defeat the zombie that drops Garlic, see Combat)
alice> QUEST COMPLETE <vlad_id>     OK ["Vlad","Quest completed! Reward: sword"]
                                    EVT UPDATE inventory=… (one Garlic less, a sword more)
                                    EVT UPDATE quests={…"quests":[]}
alice> QUESTS                       OK {"current_quests":[],"old_quests":[["Bring some garlic","He Wants to try it !","Vlad"]]}
alice> QUEST <vlad_id>              ERR 406 NO_QUEST_AVAILABLE
```

Also check a Kill quest: accept "Kill the orc" from The Keeper in the guards' hall,
defeat Benoits in the basement, then hand it in to The Keeper.

## Group Contributions

| Member | Main responsibilities |
| --- | --- |
| **bclairot** | Initial server; CLI client (menus, chat and log views, combat screen); combat system (teams, ready check, initiative, damage, effects, rewards); error-code enum and RFC deviations; shared line formatting and parsing; server events in the CLI; fight log events |
| **pamuller** | GUI client (rendering, movement, character selection, inventory, combat screen, server communication); sprites and assets; world design (`world.yaml`: rooms, NPCs, items, quests); `INVENTORY`, `TALK`, `QUEST`, `QUESTS`, `OPEN` commands;|
| **jsam** | Server networking (threads, client handling, game loop); `CONNECT`, `QUIT`, `GROUP` `MOVE` `LOOK` `TAKE` `DROP` `CHAT` commands; protocol codec; quest, room and fight update events; NPC positions and `INFO_DISPLAY`; item system (`USE`, equipment, consumables), `TRY_MOVE`|

## Resources

- RFC 42TAP: the protocol specification for this project.
- [RFC 2119](https://www.rfc-editor.org/rfc/rfc2119), [RFC 5234 (ABNF)](https://www.rfc-editor.org/rfc/rfc5234), [RFC 3629 (UTF-8)](https://www.rfc-editor.org/rfc/rfc3629).
- [The Rust Programming Language](https://doc.rust-lang.org/book/), especially the
  chapter on concurrency (threads, `mpsc` channels, `Arc<Mutex>`) and the final project
  (a multithreaded TCP server).
- [`std::net`](https://doc.rust-lang.org/std/net/) and [`std::io::BufRead`](https://doc.rust-lang.org/std/io/trait.BufRead.html) documentation.
- [Serde](https://serde.rs), [serde_json](https://docs.rs/serde_json) and [yaml_serde](https://docs.rs/yaml_serde): JSON payloads, JSON log lines and the YAML world.
- [chrono](https://docs.rs/chrono): log timestamps. [dotenvy](https://docs.rs/dotenvy): the `.env` file.
- [ratatui](https://ratatui.rs) and [crossterm](https://docs.rs/crossterm): CLI client.
- [macroquad](https://macroquad.rs): GUI client.
- [MUD on Wikipedia](https://en.wikipedia.org/wiki/Multi-user_dungeon): background on the genre.

### Use of AI

| Member | AI usage |
| --- | --- |
| **bclairot** |AI has been used as Documentation for the libs and the langage, as a reviewer and for the first draft for this readme.|
| **pamuller** |Learning Rust, finding easier ways to implement fonctions, and a graphic help (for text and rectangles coords)|
| **jsam** |Learning Rust concepts, syntax, ownership, borrowing, and best practices. Error Understanding interpreting compiler error messages and understanding their underlying causes. Debugging identifying bugs, exploring possible solutions, and troubleshooting implementation issues.|

## Appendix: room tile codes

The codes used in the room `seed` grids of `world.yaml`. They are parsed in
[utiles_assets.rs](server/src/utils/utiles_assets.rs).

| Group | Codes |
| --- | --- |
| Walls (block) | `W` / `W2` west, `E` / `E2` east, `N1` / `N2` north, `S` south, `SW` / `SE` south corners, `S4` / `S5` north corners, `DW` double, `HW` half, `WU`, `WB`, `WE`, `WC`, `WD`, `SWC`, `ASW`, `FAW`, `PI` / `FPI` pillars |
| Doors | `D` front, `Dr` front mirrored, `DL1` / `DL2` side (closed, they block); `DO1` / `DO2` open. `OPEN` switches a door between closed and open |
| Floors and ground | `F1` to `F8`, `G1` / `G2` grass, `SB` brick path, `Pu` puddle, `Sew` sewers, `Dw` dirty water (blocks) |
| Furniture | `T1` / `T2` / `T3` tables (block), `B` bed (blocks), `JN` / `JE` / `JW` jail bars (block), `Ta` table, `CF` / `CS` / `CB` chairs, `TR` throne, `Chest`, `Bi` bookshelf, `Al` alembic |
| Decorations | `.` void (blocks), `T` torch on a north wall, `Sk` skeleton, `Sp` / `RSp` spider webs, `CU` / `CD` / `CL` / `CR` / `RC` carpets, `AH` / `AC` / `AA` / `AL` / `Ar` armor, `Ax` axe, `Sw` sword, `Sh` shield, `Tre` tree, `HC` / `Hw` house, `Gr1` to `Gr3` graves, `C1` to `C4` circle |
