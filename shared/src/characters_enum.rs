use serde::{Deserialize, Serialize};
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub enum Characters {
    CharPriest,
    CharGreenKnight,
    CharRedKnight,
    CharBlueKnight,
    CharPriestFight,
    CharGreenKnightFight,
    CharRedKnightFight,
    CharBlueKnightFight,

    PnjHoodCharacter,
    PnjPriest,
    PnjPrisoner,
    PnjOldMan,
    PnjKnightStick,
    PnjCat,
    PnjRockHitter,
    PnjOrc,
    PnjBlueSkull,
    PnjZombie,
    PnjVampire,
    PnjNackedGuy,
    PnjAbsoluteGuy,
    PnjSquelettonSickle,
    PnjCooker,
}
