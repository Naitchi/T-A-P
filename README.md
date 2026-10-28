# Readme Requirements

A README.md file must be provided at the root of your Git repository. Its purpose is
to allow anyone unfamiliar with the project (peers, staff, recruiters, etc.) to quickly
understand what the project is about, how to run it, and where to find more information
on the topic.

The README.md must include at least:

 - The very first line must be italicized and read: This project has been created as part
of the 42 curriculum by <login1>[, <login2>[, <login3>[...]]].
 - A “Description” section that clearly presents the project, including its goal and a
brief overview.
 - An “Instructions” section containing any relevant information about compilation,
installation, and/or execution.
 - A “Resources” section listing classic references related to the topic (documen-
tation, articles, tutorials, etc.), as well as a description of how AI was used —
specifying for which tasks and which parts of the project.

➠ Additional sections may be required depending on the project (e.g., usage
examples, feature list, technical choices, etc.).
Any required additions will be explicitly listed below.

For this project, the following additional sections are required in your README.md:

 - A "Architecture" section explaining your server design choices (dispatcher/router
vs inline handling, concurrency model, etc.).
 - A "Protocol Implementation" section documenting any deviations from RFC
42TAP and justifying your choices.
 - A "Combat System" section describing your turn-based combat mechanics, dam-
age formulas, initiative order, and additional combat commands (DEFEND, FLEE,
etc.).
 - A "Quest System" section explaining your quest progression mechanics, comple-
tion validation, and reward systems.
 - A "World Design" section describing your world layout, room connections, NPC
roles, and item distribution.
 - A "Server Logging" section documenting your logging implementation, including
log format, event types, output destinations, and how to monitor server behavior
and detect abuse patterns.
 - A "Group Contributions" section clearly indicating each team member’s respon-
sibilities and contributions to different components (server, CLI client, GUI client,
world design, etc.).
 - A "Building and Running" section with detailed instructions for your chosen
building tool and how to run each component (server, CLI client, GUI client).
 - A "Testing" section explaining how to test the multiplayer functionality, combat
system, and quest mechanics.
Your README must be written in English.
Pour run le programme: cargo run


modif map:

walls:
"DW"  => walls double,
"W"   => walls west,
"E"     => walls est,
"N1"  => walls nord design 1,
"N2"    => walls nord design 2,
"S"     => walls sud,
"SW"    => walls angle sud west,
"SE"    => walls angle sud est,
"S5"    => walls nord angle,
"S4"    => walls nord angle,

doorS:
"D"     => door face,
"Dr"    => door face symetry,
"DL1"   => door lateral,
"DL2"   => door lateral symetry,
"DO1"   => door open (door but remove collisons),
"DO2"   => door open (door but remove collisons),

floors:
"F1"    => floor design 1,
"F2"    => floor design 2,
"F3"    => floor design 3,
"F4"    => floor design 4,
"F5"    => floor design 5,
"F6"    => floor design 6,
"F7"    => floor design 7,
"F8"    => floor design 8,

DECOS:
"."     => empty,
"T"     => Torche on walls nord,
"Sk"    => crane,
"Chest" => chest,
"Sp2"   => spider web 1,
"Sp1"   => spider web 2,
"Pot"   => Potion,



Bonjour si ide quete merci proposer de la forme:


Votre login
Ou vous etes
Quel endroit photographier
raison (lore, pq les gens doivent aller la bas)

pdupont
dans le afk
photographier la cantine
raison: Ca fait 3 j que j'ai oas mange g faim
