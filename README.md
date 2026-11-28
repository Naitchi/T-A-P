*This project has been created as part of the 42 curriculum by bclairot, pamuller, jsam.*

# T-A-P — The Answer Protocol MUD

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
- **CLI client**: a terminal UI built with [ratatui](https://ratatui.rs), with
  menus for every command, separate chat and log views, and a combat screen.
- **GUI client**: a 2D top-down client built with [macroquad](https://macroquad.rs).
  Rooms are drawn from tiles, the player moves with the keyboard, and the
  client has an inventory, a quest journal and a combat screen.

## Instructions

Quick start, from the repository root (needs a Rust toolchain):

```sh
cargo install-deps      # download dependencies
cargo run-server        # terminal 1: start the server on port 4242
cargo run-client        # terminal 2: terminal client
cargo run-client-gui    # terminal 3: graphical client
```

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

### Running each component

**Server.** Run `cargo run-server` **from the repository root**: the world is loaded
from the relative path `server/config/world.yaml`. The server listens on
`0.0.0.0:4242` on every interface.

**CLI client.** Run `cargo run-client`, type a username and press `Enter`. The client
connects to `0.0.0.0:4242`, which reaches a server on the same machine. Once
connected:

| Key | Action |
| --- | --- |
| `←` / `→` | Choose an action (Look, Move, Chat, Take, Inventory, Talk, Attack, Status, Quest, Quests, Who, Group, Quit) |
| `Enter` | Run the action, or confirm the selection or text input |
| `↑` / `↓` | Scroll, or move the cursor on the combat screen |
| `Esc` | Go back (combat screen) or quit |

**GUI client.** Run `cargo run-client-gui`, enter a username and pick a character.
The server address is set in
[client/src/bin/gui/connect_interface.rs](client/src/bin/gui/connect_interface.rs)
(`init("192.168.122.1:4242")`). Change it to `127.0.0.1:4242` to play on a single
machine.

| Key | Action |
| --- | --- |
| `W` `A` `S` `D` | Move. Walking off the edge of the room through an opening changes room |
| `T` | Talk to the NPCs within one tile |
| `Q` | Ask the NPCs within one tile for a quest |
| `G` | Pick up the items in the room |
| `I` | Open or close the inventory (use and equip items) |
| `J` | Open or close the quest journal |
| `Enter` | Type a chat message (room chat by default) |
| `Esc` | Quit |

Chat shortcuts in the GUI: `/GLOBAL msg`, `/ROOM msg`, `/GROUP msg`,
`/GROUP CREATE`, `/INVITE <player>`, `/JOIN <group>`, `/LEAVE`, `/ATTACK JOIN <player>`.

**Raw protocol.** The server can be driven by hand with netcat:

```sh
nc localhost 4242
```

## Architecture

### Workspace layout

| Path | Role |
| --- | --- |
| [shared/src/protocol/](shared/src/protocol/) | Wire types used by both sides: `CommandValue` (`OK` replies), `ServerEvent` (`EVT` lines), `ProtocolError` (`ERR` codes) and the JSON views (`Room`, `ItemView`, `QuestView`, `Fight`...). Also has the client-side parsers and human-readable messages |
| [server/src/network/](server/src/network/) | TCP accept loop, per-client reader and writer threads, the game loop, and the `username → sender` table (`ClientConnections`) |
| [server/src/protocol/](server/src/protocol/) | Decoder that turns a text line into a `Command` |
| [server/src/game/](server/src/game/) | World state (`WorldData`), entities, items, fights, groups, YAML loader |
| [server/src/game/world_data_cmd/](server/src/game/world_data_cmd/) | One file per command (`cmd_look.rs`, `cmd_attack.rs`...) |
| [server/src/game/handle_events.rs](server/src/game/handle_events.rs) | Chooses which players receive each event |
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
                                         │  replies and events, as text lines
                     ┌───────────────────┴───────────────────┐
                     ▼            one mpsc channel per client ▼
client ◀──TCP── writer thread                        writer thread ──TCP──▶ client
```

- **Accept loop** (main thread): accepts TCP connections and starts one handler per client.
- **Reader thread** (one per client): reads lines with `BufReader::read_line`, decodes
  them (command names are case-insensitive), checks the session state
  (`203 NOT_CONNECTED` before `CONNECT`, `202 ALREADY_CONNECTED` after it) and puts the
  `Command` on the game loop's channel.
- **Game loop thread** (one): every 16 ms it takes all pending commands, runs them on
  `WorldData` in order, sends the reply to the sender and sends each event to the
  players who should receive it.
- **Writer thread** (one per client): owns the write half of the socket and writes
  every string it receives. Two internal messages never reach the wire:
  `CLIENT CONNECT <name>` marks the session as authenticated, and `CLIENT QUIT`
  stops the reader.

**Why.** Only the game loop changes the world, so two commands never interleave: no
half-applied moves, no item taken twice, and no lock ordering to get right. Commands
run in arrival order, which keeps fights deterministic. The cost is two threads per
client, which is fine for a MUD with tens of players. The fixed 60 Hz tick also keeps
latency under about 16 ms for the GUI, which keeps sending `TRY_MOVE` while a
movement key is held.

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
succeeds, the game loop moves the session's sender to the username. If a client closes
the socket or a read fails, its reader thread sends a synthetic `QUIT` to the game
loop. The player then leaves their fight and group and is removed from the world. The
`EVT ROOM PRESENCE LEAVE` and `EVT UPDATE room` recipients are computed after the
removal, so the departed player is never listed in them.

## Protocol Implementation

The server follows RFC 42TAP: TCP, UTF-8, one message per line ending in `\n`,
`OK hello proto=1` on connection, case-insensitive command names, and `OK` / `ERR` /
`EVT` lines. The choices and deviations are listed below.

### Identifiers instead of display names

NPCs are addressed by their **runtime UUID** and items by their **id**, both returned
by `LOOK` (RFC §8.3 allows canonical IDs). Players are addressed by username. Two NPCs
of the same type would otherwise be ambiguous. With ids, the clients show multi-word
names such as "Frothy Ale" or "Stone of creation" but never need to send them.

### Responses that differ from the RFC

| Command | Our reply | Reason |
| --- | --- | --- |
| `LOOK` | `OK {"id","name","description","exits","players_coord","items","npcs","walls","players_in_fight","npc_descriptions"}`, a flat room object | Same shape as `EVT UPDATE room=`, so both clients use one parser. The GUI needs tiles, coordinates and NPC stats to draw the room |
| `MOVE <north\|south\|east\|west>` | `OK room=<room_id>` | As in the RFC. Directions are lowercase |
| `INVENTORY` | `OK {"size":10,"items":[ItemView...]}` | Clients need names, types and stat changes, not just ids |
| `TALK <npc_id>` | `OK ["<npc name>","<line>"]` | The client can show who is speaking. Lines rotate separately for each player |
| `STATUS` | `OK {"stats":{"hp","hp_max","attack","defense","speed"},"status":"healthy\|combat"}` | Exposes every stat used by combat |
| `QUEST <npc_id>` | `OK Quest <quest_id> is added to your quest journal`, then `EVT UPDATE quests=` | The full quest arrives in the event |
| `QUESTS` | `OK [["<name>","<description>","<giver>"], ...]` | Active quests only |
| `ATTACK ...` | See [Combat System](#combat-system) | The RFC leaves combat open |
| `GROUP CREATE` | `OK group=<creator username>` | The group is named after its creator |

### Additional commands

| Command | Purpose |
| --- | --- |
| `ATTACK JOIN <player>`, `ATTACK READY`, `ATTACK UNREADY`, `ATTACK TARGET <npc_id> [punch\|death_glare]`, `ATTACK FLEE` | Combat, see [Combat System](#combat-system) |
| `USE <item_id> <target_id>` | Drink or eat a consumable (on yourself or someone in the room), or equip or unequip an item (on yourself) |
| `INFO_DISPLAY` | GUI: room tiles and the state of every player and NPC in the room |
| `TRY_MOVE <N\|S\|E\|W>` | GUI: move 0.1 tile inside the room. The server checks walls and replies `try_move=<x>,<y>` |

### Additional events

| Event | Sent to | When |
| --- | --- | --- |
| `EVT UPDATE room=<json>` | Players in the room | Connect, move, take, drop, fight end, respawn, quit |
| `EVT UPDATE inventory=<json>` | The owner | Take, drop, use, loot |
| `EVT UPDATE quests=<json>` | The player | Quest accepted |
| `EVT UPDATE fight=<json>` | Players in the fight | After every fight action |
| `EVT UPDATE state=<json>` | The player | After `STATUS` or `USE` |
| `EVT FIGHT INIT <player>` | Other players in the room | A fight was created and can be joined |
| `EVT FIGHT JOIN <player>` | Players already in the fight | Someone joined |
| `EVT FIGHT LOG <json>` | Players in the fight | Each hit, effect, effect tick, item use, death, flee |
| `EVT FIGHT REWARD <json>` | Each player in the fight | End of the fight: win or loss, loot |
| `EVT PLAYER RESPAWN <json>` | The dead player | Respawn at the entrance |
| `EVT ITEM USED <json>` | The player | Item used outside a fight |
| `EVT GROUP INVITED <player>` | Group members | A member invited someone |
| `EVT GROUP LEADER <group>` | Group members | The leader left and another member took over |

The RFC events `ROOM PRESENCE ENTER/LEAVE`, `ROOM/GLOBAL/GROUP CHAT` and
`GROUP INVITE/JOIN/LEAVE` are implemented. `EVT STATS players=` is not implemented
yet.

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
| 400 | `INVALID_ARGUMENTS` | Wrong number of arguments, unknown `CHAT` scope |
| 400 | `INVALID_UTF8` | The line is not valid UTF-8 (the connection stays open) |
| 403 | `NOT_INVITED` | `GROUP JOIN` without an invitation |
| 404 | `PLAYER_NOT_FOUND` | Target player is not connected, or not in the room for `ATTACK JOIN` |
| 404 | `GROUP_NOT_FOUND` | `GROUP JOIN` on a group that does not exist |
| 407 | `NOT_IN_FIGHT` | `ATTACK READY`, `UNREADY`, `TARGET` or `FLEE` outside a fight |
| 407 | `TARGET_NOT_IN_FIGHT` | `ATTACK JOIN` on a player who is not fighting |
| 408 | `ALREADY_IN_FIGHT` | `ATTACK JOIN` while already fighting |
| 408 | `NPC_ALREADY_IN_FIGHT` | `ATTACK` on an NPC fighting someone else; use `ATTACK JOIN <player>` |
| 409 | `NOT_YOUR_TURN` | `ATTACK TARGET`, `ATTACK FLEE` or `USE` during another fighter's turn |
| 410 | `FIGHT_ALREADY_STARTED` | `ATTACK READY`, `UNREADY` or `JOIN` once the fight is running |
| 411 | `FIGHT_NOT_STARTED` | `ATTACK TARGET`, `ATTACK FLEE` or `USE` before the fight starts |
| 412 | `NPC_NOT_OPPONENT` | `ATTACK` on a hostile NPC that is not part of the current fight |
| 412 | `TARGET_NOT_FOUND` | `USE` on a target that is not in the room, or not in your fight |
| 413 | `ITEM_NOT_USABLE` | `USE` on gold or a quest item |
| 414 | `ITEM_IN_USE` | `DROP` on an equipped item or a quest item |
| 415 | `INVALID_TARGET` | `USE` of equipment on someone else |
| 902 | `INTERNAL_ERROR` | Server-side inconsistency; details are kept in the server output |

We also made these choices where the RFC leaves room:

- `QUEST` on a quest the player already has answers `406 NO_QUEST_AVAILABLE`, like a
  completed quest: the NPC has nothing new to offer.
- `ATTACK` on a dead NPC answers `404 NPC_NOT_FOUND`.
- `900 CONNECTION_FAILED` is sent when the session cannot be set up after the TCP
  accept, and `901 SEND_FAILED` when a response cannot be encoded.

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
   fled). The status becomes `REDWIN` or `BLUEWIN`, and each player receives
   `EVT FIGHT REWARD`.

After every action, all players in the fight receive `EVT FIGHT LOG` entries (shown
by the clients as "Zombie hits alice for 10 damage.") and `EVT UPDATE fight`.

### Actions on your turn

| Command | Effect |
| --- | --- |
| `ATTACK TARGET <npc_id>` or `... punch` | Hit the target for the damage given by the formula below |
| `ATTACK TARGET <npc_id> death_glare` | No damage. The target gets **−10 defense for 3 turns** |
| `USE <item_id> <target_id>` | Use an item on yourself or another fighter. Consumables with an effect (for example *Rotten Flesh*: poison, −5 HP per turn for 5 turns) apply it as a fight effect |
| `ATTACK FLEE` | **50% chance** to leave the fight. A failed attempt still uses up your turn |

There is no `DEFEND` command. `death_glare` and items with effects play the
tactical role instead.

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
instead of stacking. Used outside a fight, a consumable applies its whole effect at once
(amount × turns).

### NPC behaviour

On its turn, an NPC attacks the first member of the opposing team, which is the player
who started the fight while they are still in it. This is simple and predictable: the
player who starts a fight also takes the hits for the group.

### Death, respawn and rewards

- **Player death**: the player respawns at the entrance with **half of their max HP**
  (`EVT PLAYER RESPAWN`). The subject forbids permadeath.
- **NPC death**: the NPC is removed from the room and does not come back until the
  server restarts.
- **Loot**: each player on the winning team receives **their own copy** of the
  inventory of every defeated NPC, as defined in `world.yaml` (Zombie: Rotten Flesh,
  Benoit the orc: underware). Groups are not penalised for fighting together.
- **Disconnect**: a player who disconnects leaves the fight as if they had fled. A
  fight with no human left is discarded.

## Quest System

Quests are defined in [world.yaml](server/config/world.yaml) and linked to an NPC
through its `quest` field:

```yaml
quests:
  bring_food:
    name: "Bring food"
    description: "Find something to eat"
    needs:   [["rotten_flesh", 1]]   # items to bring (item key, count)
    success: [["gold", 30]]          # reward (item key, count)
npcs:
  prisoner:
    name: "Michel"
    quest: "bring_food"
```

### Progression

- **Accept**: `QUEST <npc_id>`. The NPC must be in your room. The quest is added to
  your active quests and `EVT UPDATE quests=` sends the full journal (needs and rewards)
  to your client (`J` in the GUI). The server answers `406 NO_QUEST_AVAILABLE` if the
  NPC has no quest or if the quest is already active or finished.
- **List**: `QUESTS` returns your active quests with the name of their giver.
- **Quest items** (`item_type: !Special`): `TAKE` gives you a copy and leaves the
  original in the room, so every player can get one. They cannot be dropped
  (`414 ITEM_IN_USE`) or used (`413 ITEM_NOT_USABLE`).

### Completion and rewards

> **Not implemented yet.** The data is ready: `needs` and `success` are loaded,
> `Entity::finish_quest` moves a quest from active to finished, and `EVT FIGHT REWARD`
> has a `quests_advancement` field. But no code checks `needs` or hands out the
> `success` items yet.
>
> **TODO (team):** describe the chosen completion check (automatic on pickup or kill,
> or a command at the giver), how rewards reach the inventory, and the completed
> quests in `QUESTS`.

### Quests in the world

| Quest | Giver (room) | Objective | Reward |
| --- | --- | --- | --- |
| Bring food | Michel, the prisoner (test2) | Bring 1 Rotten Flesh (zombie loot) | 30 gold |
| Bring some clothes | Rodolph (test2) | Bring 1 underware (test1, or loot from Benoit) | 10 gold |
| Kill the orc | The Keeper (test1) | Defeat Benoit the orc | 5 gold |
| Discover the truth | The Man Who Know (entrance) | Bring 10 `tiles` (item not defined yet) | Stone of creation |
| For those who came before | Basher (test2) | Bring the Stone of creation | — |
| A lost fight | The Man Who Creates (not placed yet) | Defeat him | The stone of reality |

## World Design

### Layout

```
              ┌───────────┐
              │   test1   │  Zombie, The Keeper, Benoit (orc)
              │  room_1   │  items: Frothy Ale, underware
              └─────┬─────┘
                 north│south
              ┌─────┴─────┐   east / west   ┌───────────┐
   spawn ───▶ │ entrance  │─────────────────│   test2   │  Michel, Basher,
              │  start    │                 │  room_2   │  Vlad, Rodolph
              └───────────┘                 └───────────┘
  The Man Who Know
  items: Frothy Ale, gold, Stone of creation
```

`room_3` ("test3") is defined, with an exit north to the entrance, but no room leads
to it yet.

Players spawn in the entrance with 100 HP and 10 attack, defense and speed. NPCs get
random, distinct positions inside their room when the server starts.

### NPCs and roles

| NPC | Room | Role | HP | Loot |
| --- | --- | --- | --- | --- |
| The Man Who Know | entrance | Quest giver | max | — |
| Zombie | test1 | Enemy | 10 | Rotten Flesh |
| The Keeper (knight) | test1 | Quest giver | 125 | — |
| Benoit (orc) | test1 | Enemy | 100 | underware |
| Michel (prisoner) | test2 | Quest giver | 25 | — |
| Basher (rock) | test2 | Enemy and quest giver | 300 | — |
| Vlad (vampire) | test2 | Dialogue | 500 | — |
| Rodolph (naked man) | test2 | Quest giver | 5 | — |

Also defined but not placed yet: Shop Keeper (merchant), Healing Bob (priest), cat,
soul (skull), Death, and The Man Who Creates (final enemy). Most NPCs have dialogue
lines that rotate on each `TALK`.

### Items

| Item | Type | Effect | Found |
| --- | --- | --- | --- |
| Frothy Ale | Consumable (2 uses) | +50 HP | entrance, test1 |
| potion | Consumable | +20 HP | not placed yet |
| Rotten Flesh | Consumable | Poison: −5 HP per turn for 5 turns | Zombie loot |
| underware | Equipment (legs) | −10 defense | test1, Benoit loot |
| gold | Currency | — | entrance |
| Stone of creation | Quest item | — | entrance |
| The stone of reality | Quest item | — | Reward of "A lost fight" |

Items are unique instances (RFC §8.1): `TAKE` removes the item from the room and
`DROP` puts it back. Loot and quest-item copies get fresh ids.

### Editing rooms

Each room has a `seed`: a grid where every row is a string of space-separated cells.
A cell can stack several codes separated by commas (for example `F1,Chest`). Walls and
closed doors block movement. A `.` cell is empty, and walking off the grid through an
opening changes room in the GUI.

| Group | Codes |
| --- | --- |
| Walls | `DW` double, `W` west, `E` east, `N1` / `N2` north (two designs), `S` south, `SW` / `SE` south corners, `S4` / `S5` north corners |
| Doors | `D` front, `Dr` front mirrored, `DL1` / `DL2` side, `DO1` / `DO2` open (no collision) |
| Floors | `F1` to `F8` (eight designs) |
| Decorations | `.` empty, `T` torch on a north wall, `Sk` skull, `Chest`, `Sp1` / `Sp2` spider webs, `Pot` potion |

## Server Logging

### Current implementation

The server writes plain text lines to **stdout** (normal activity) and **stderr**
(errors and warnings). To keep a log file while watching it live:

```sh
cargo run-server 2>&1 | tee server.log
```

| Line | Stream | Meaning |
| --- | --- | --- |
| `Server started` | stdout | World loaded, listening |
| `Client connected: <ip>:<port>` | stdout | New TCP connection |
| `Client disconnected` | stdout | Session closed |
| `ERR <code> <MESSAGE>: <detail>` | stdout | Every error sent to a client; for `902` the detail gives the internal cause |
| `Invalid command from <ip>:<port>: <error>` | stderr | A line that could not be decoded |
| `Read error` / `Write error` / `Client handler error` / `Connection error` | stderr | Socket problems |
| `Warning: tick overflowed duration <d>` | stderr | A game-loop tick took more than 16 ms |

### Monitoring and abuse detection

```sh
# rapid reconnections: connections per IP
grep -o 'Client connected: [0-9.]*' server.log | sort | uniq -c | sort -rn
# malformed-command flooding: invalid lines per IP
grep -o 'Invalid command from [0-9.]*' server.log | sort | uniq -c | sort -rn
# overload: ticks slower than 16 ms
grep -c 'tick overflowed' server.log
```

### Missing compared with the subject

> **TODO:** the subject requires structured (JSON) logs with timestamps and levels
> (INFO / WARN / ERROR), one entry for every command (player and parameters) and
> every reply, world changes (item moves, NPC interactions, combat results), quest
> events, and automatic detection of command flooding and rapid connections. None of
> this is implemented yet, and some debug dumps (fight structs, NPC ids) still go to
> stdout.

## Testing

There are no automated tests yet: `cargo test` builds the workspace but runs nothing.
Everything below is tested by hand with several clients. `nc` sessions show the raw
protocol, and the CLI and GUI clients show what players see.

### Multiplayer

Start the server, then connect three clients (for example the CLI, the GUI and `nc`)
with different usernames:

- `CONNECT` with a name already in use → `ERR 201 NAME_IN_USE`.
- `WHO` → `OK players=3`.
- Move one player between rooms: the others receive `EVT ROOM PRESENCE ENTER/LEAVE`
  and `EVT UPDATE room`.
- `CHAT ROOM hi`, `CHAT GLOBAL hi`, `CHAT GROUP hi`: check who receives each one.
- `GROUP CREATE`, `GROUP INVITE <p>`, `GROUP JOIN <group>`, `GROUP LEAVE`, and
  disconnecting the leader (`EVT GROUP LEADER`).
- Kill a client (Ctrl-C): the others see it leave, and the server keeps running.

Robustness checks with `nc`:

```sh
printf 'LOOK\n' | nc localhost 4242          # ERR 203 NOT_CONNECTED
printf '\xff\xfe\n' | nc localhost 4242      # ERR 400 INVALID_UTF8
```

### Combat

Two players, `alice` and `bob`, both send `MOVE north`. `alice` sends `LOOK` to get
the zombie's id:

```
alice> ATTACK <zombie_id>          OK {"id":"…","player_turn":null,…}
bob   <                            EVT FIGHT INIT alice
bob  > ATTACK JOIN alice           OK {…}            (alice: EVT FIGHT JOIN bob)
alice> ATTACK READY
bob  > ATTACK READY                fight starts, "player_turn":"alice"
alice> ATTACK TARGET <zombie_id>   OK {"attacker_hp":100,"target_hp":0,"damage":10,"status":"victory"}
both  <                            EVT FIGHT LOG {"actor":"alice","action":{"Hit":{"target":"Zombie","damage":10}}}
                                   EVT FIGHT LOG {"actor":"Zombie","action":"Death"}
                                   EVT UPDATE inventory=… (Rotten Flesh)
                                   EVT FIGHT REWARD {"result":"Win","reward":["Rotten Flesh"],…}
```

Also check: `ATTACK TARGET` out of turn (`409`), `ATTACK FLEE` (both outcomes),
`death_glare` followed by a punch (20 damage), a player dying against Basher (300 HP)
(`EVT PLAYER RESPAWN`, half HP, back at the entrance), and a disconnect during a fight.

### Quests

```
alice> MOVE east
alice> LOOK                        (Michel's id)
alice> QUEST <michel_id>           OK Quest … is added to your quest journal
                                   EVT UPDATE quests={…"name":"Bring food"…}
alice> QUESTS                      OK [["Bring food","Find something to eat","Michel"]]
alice> QUEST <michel_id>           ERR 406 NO_QUEST_AVAILABLE
```

Also check `TAKE` and `DROP` on the Stone of creation (a copy stays in the room, and
`DROP` gives `414`).

## Group Contributions

| Member | Main responsibilities |
| --- | --- |
| **bclairot** | Initial server and GUI skeleton; CLI client (menus, chat and log views, combat screen); combat system (teams, ready check, initiative, damage, effects, rewards); error-code enum and RFC deviations; shared line formatting and parsing; server events in the CLI; fight log events |
| **pamuller** | GUI client (rendering, movement, character selection, inventory, combat screen, server communication); sprites and assets; world design (`world.yaml`: rooms, NPCs, items, quests); `MOVE`, `LOOK`, `TAKE`, `DROP`, `INVENTORY`, `TALK` commands; quest commands |
| **jsam** | Server networking (threads, client handling, game loop); `QUIT` and `GROUP` commands; protocol codec; quest, room and fight update events; NPC positions and `INFO_DISPLAY`; item system (`USE`, equipment, consumables) |

## Resources

- [RFC 42TAP](protocol-rfc.html): the protocol specification for this project.
- [RFC 2119](https://www.rfc-editor.org/rfc/rfc2119), [RFC 5234 (ABNF)](https://www.rfc-editor.org/rfc/rfc5234), [RFC 3629 (UTF-8)](https://www.rfc-editor.org/rfc/rfc3629).
- [The Rust Programming Language](https://doc.rust-lang.org/book/), especially the
  chapter on concurrency (threads, `mpsc` channels, `Arc<Mutex>`) and the final project
  (a multithreaded TCP server).
- [`std::net`](https://doc.rust-lang.org/std/net/) and [`std::io::BufRead`](https://doc.rust-lang.org/std/io/trait.BufRead.html) documentation.
- [Serde](https://serde.rs) and [serde_json](https://docs.rs/serde_json): JSON payloads and YAML config.
- [ratatui](https://ratatui.rs) and [crossterm](https://docs.rs/crossterm): CLI client.
- [macroquad](https://macroquad.rs): GUI client.
- [MUD on Wikipedia](https://en.wikipedia.org/wiki/Multi-user_dungeon): background on the genre.

### Use of AI

> **TODO (team):** each member should list what they used AI for and on which parts.
