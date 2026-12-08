use shared::characters_enum::Characters;
use shared::tiles_enum::Tile;

pub fn stuff_coord(stuff_name: &str) -> (f32, f32) {
    match stuff_name {
        "boots" => (0.0, 0.0),
        "gloves" => (1.0, 0.0),
        "chest" => (2.0, 0.0),
        "helmet" => (3.0, 0.0),
        "underware" => (0.0, 1.0),

        "axe" => (4.0, 1.0),
        "sword" => (5.0, 1.0),
        "shield" => (6.0, 1.0),

        "fire" => (4.0, 0.0),
        "water" => (5.0, 0.0),
        "blood" => (6.0, 0.0),
        _ => (2.0, 1.0),
    }
}

pub fn items_coord(stuff_name: &str) -> (f32, f32, f32) {
    match stuff_name {
        "gold" => (0.0, 0.0, 0.0),
        "Frothy Ale" => (1.0, 0.0, 0.0),
        "Stone of creation" => (2.0, 0.0, 1.0),
        "Rotten Flesh" => (3.0, 0.0, 0.0),
        "underware" => (3.0, 1.0, 0.0),
        "potion" => (2.0, 1.0, 0.0),
        "axe" => (0.0, 1.0, 1.0),
        "sword" => (1.0, 1.0, 1.0),
        "shield" => (0.0, 2.0, 1.0),

        "boots" => (1.0, 2.0, 1.0),
        "gloves" => (2.0, 2.0, 1.0),
        "chest" => (3.0, 2.0, 1.0),
        "helmet" => (4.0, 2.0, 1.0),

        _ => (0.0, 1.0, 0.0),
    }
}

pub fn character_coord(character: &Characters) -> (f32, f32) {
    match character {
        Characters::CharPriest => (0.0, 1.0),
        Characters::CharGreenKnight => (1.0, 1.0),
        Characters::CharRedKnight => (2.0, 1.0),
        Characters::CharBlueKnight => (3.0, 1.0),
        Characters::CharPriestFight => (0.0, 0.0),
        Characters::CharGreenKnightFight => (1.0, 0.0),
        Characters::CharRedKnightFight => (2.0, 0.0),
        Characters::CharBlueKnightFight => (3.0, 0.0),

        Characters::PnjHoodCharacter => (0.0, 0.0),
        Characters::PnjPriest => (1.0, 0.0),
        Characters::PnjPrisoner => (2.0, 0.0),
        Characters::PnjOldMan => (3.0, 0.0),
        Characters::PnjKnightStick => (4.0, 0.0),
        Characters::PnjCat => (5.0, 0.0),
        Characters::PnjRockHitter => (6.0, 0.0),
        Characters::PnjOrc => (0.0, 1.0),
        Characters::PnjBlueSkull => (1.0, 1.0),
        Characters::PnjZombie => (2.0, 1.0),
        Characters::PnjVampire => (3.0, 1.0),
        Characters::PnjNackedGuy => (4.0, 1.0),
        Characters::PnjAbsoluteGuy => (5.0, 1.0),
        Characters::PnjSquelettonSickle => (6.0, 1.0),
        Characters::PnjCooker => (0.0, 2.0),
    }
}

pub fn switch_character(character: Characters) -> Characters {
    match character {
        Characters::CharPriest => Characters::CharPriestFight,
        Characters::CharGreenKnight => Characters::CharGreenKnightFight,
        Characters::CharRedKnight => Characters::CharRedKnightFight,
        Characters::CharBlueKnight => Characters::CharBlueKnightFight,
        Characters::CharPriestFight => Characters::CharPriest,
        Characters::CharGreenKnightFight => Characters::CharGreenKnight,
        Characters::CharRedKnightFight => Characters::CharRedKnight,
        Characters::CharBlueKnightFight => Characters::CharBlueKnight,
        _ => character,
    }
}

pub fn character_type(character: &Characters) -> bool {
    match character {
        Characters::CharPriest
        | Characters::CharGreenKnight
        | Characters::CharRedKnight
        | Characters::CharBlueKnight
        | Characters::CharPriestFight
        | Characters::CharGreenKnightFight
        | Characters::CharRedKnightFight
        | Characters::CharBlueKnightFight => true,
        _ => false,
    }
}

pub fn rotate_tile(tile: &Tile) -> (f32, bool, bool) {
    match tile {
        Tile::Doorrev => (0.0, true, false),
        Tile::DoorOpen0 => (0.0, false, false),
        Tile::DoorOpen1 => (std::f32::consts::PI, false, true),
        Tile::DoorOpen2 => (std::f32::consts::FRAC_PI_2, true, false),
        Tile::DoorOpen3 => (0.0, true, false),

        _ => (0.0, false, false),
    }
}

pub fn tile_coord(tile: &Tile) -> (f32, f32, f32) {
    match tile {
        Tile::Empty => (0.0, 0.0, 0.0),

        //walls
        Tile::WWall1 => (0.0, 0.0, 2.0),
        Tile::WWall2 => (0.0, 1.0, 2.0),
        Tile::DoubleWall => (3.5, 5.0, 2.0),
        Tile::NWall1 => (1.0, 0.0, 1.0),
        Tile::NWall2 => (3.0, 0.0, 1.0),
        Tile::SwAngle => (0.0, 4.0, 1.0),
        Tile::S5 => (0.0, 5.0, 2.0),
        Tile::S4 => (3.0, 5.0, 2.0),
        Tile::SWall => (1.0, 4.0, 1.0),
        Tile::SeAngle => (5.0, 4.0, 1.0),
        Tile::EWall1 => (5.0, 0.0, 2.0),
        Tile::EWall2 => (5.0, 1.0, 2.0),
        Tile::WallClose => (2.0, 0.0, 1.0),
        Tile::WallUp => (2.0, 1.0, 1.0),
        Tile::WallSub => (2.0, 2.0, 1.0),
        Tile::WallEnd => (2.0, 3.0, 1.0),
        Tile::Pillar => (4.0, 0.0, 1.0),
        Tile::FlipPillar => (1.0, 3.0, 1.0),
        Tile::WallDiag => (4.0, 1.0, 1.0),
        Tile::AngleSouthWall => (0.0, 2.0, 1.0),
        Tile::SouthWallClose => (1.0, 2.0, 1.0),
        Tile::HalfWall => (1.0, 1.0, 1.0),
        Tile::FlipAngleWall => (0.0, 3.0, 1.0),

        //floors
        Tile::Floor1 => (6.0, 0.0, 0.0),
        Tile::Floor2 => (7.0, 0.0, 0.0),
        Tile::Floor3 => (8.0, 0.0, 0.0),
        Tile::Floor4 => (9.0, 0.0, 0.0),
        Tile::Floor5 => (6.0, 1.0, 0.0),
        Tile::Floor6 => (7.0, 1.0, 0.0),
        Tile::Floor7 => (8.0, 1.0, 0.0),
        Tile::Floor8 => (9.0, 1.0, 0.0),

        Tile::Void => (8.0, 7.0, 0.0), // bg color

        //decorations
        Tile::Door => (7.0, 3.0, 1.0),
        Tile::Doorrev => (7.0, 3.0, 1.0),
        Tile::DoorOpen0 => (7.0, 5.0, 1.0),
        Tile::DoorOpen1 => (7.0, 5.0, 1.0),
        Tile::DoorOpen2 => (7.0, 5.0, 1.0),
        Tile::DoorOpen3 => (7.0, 3.0, 1.0),
        Tile::LatDoor1 => (7.0, 5.0, 2.0),
        Tile::LatDoor2 => (7.0, 4.0, 2.0),
        Tile::Skeleton => (7.0, 7.0, 0.0),
        Tile::Chest => (0.0, 8.0, 1.0),
        Tile::NTorch => (0.0, 9.0, 1.0),
        Tile::Trone => (9.0, 4.0, 1.0),
        Tile::CarpetUp => (8.0, 5.0, 0.0),
        Tile::CarpetDown => (8.0, 6.0, 0.0),
        Tile::CarpetLeft => (9.0, 6.0, 0.0),
        Tile::CarpetRight => (9.0, 7.0, 0.0),
        Tile::RedCarpet => (9.0, 5.0, 0.0),
        Tile::JailN => (9.0, 8.0, 1.0),
        Tile::JailE => (8.0, 8.0, 2.0),

        //collectibles
        Tile::Key1 => (8.0, 8.0, 0.0),
        Tile::Key2 => (9.0, 9.0, 0.0),
        Tile::Pot => (9.0, 8.0, 0.0),

        Tile::ArmorHelmet => (4.0, 8.0, 1.0),
        Tile::ArmorChest => (5.0, 8.0, 1.0),
        Tile::ArmorArm => (6.0, 8.0, 1.0),
        Tile::ArmorLegs => (7.0, 8.0, 1.0),
        Tile::Axe => (4.0, 9.0, 1.0),
        Tile::Sword => (5.0, 9.0, 1.0),
        Tile::Shield => (6.0, 9.0, 1.0),
        Tile::Armor => (7.0, 9.0, 1.0),
        Tile::ChairSide => (9.0, 3.0, 1.0),
        Tile::ChairFront => (8.0, 3.0, 1.0),
        Tile::Table => (8.0, 4.0, 2.0),
        Tile::Bed => (9.0, 2.0, 2.0),

        Tile::Grass1 => (0.0, 7.0, 0.0),
        Tile::Grass2 => (1.0, 7.0, 0.0),
        Tile::Tree => (1.0, 8.0, 1.0),
        Tile::BrickPath => (2.0, 7.0, 0.0),
        Tile::HouseCorner => (4.0, 3.0, 1.0),
        Tile::HouseWall => (3.0, 3.0, 1.0),
        Tile::Grave1 => (2.0, 9.0, 1.0),
        Tile::Grave2 => (3.0, 9.0, 1.0),
        Tile::Grave3 => (2.0, 8.0, 1.0),
        Tile::Circle1 => (4.0, 6.0, 0.0),
        Tile::Circle2 => (5.0, 6.0, 0.0),
        Tile::Circle3 => (4.0, 7.0, 0.0),
        Tile::Circle4 => (5.0, 7.0, 0.0),
        Tile::Alambic => (6.0, 7.0, 2.0),
        Tile::Bibli => (6.0, 6.0, 2.0),
        Tile::Spider => (6.0, 2.0, 0.0),
        Tile::RevSpider => (5.0, 2.0, 0.0),
        Tile::Puddle => (7.0, 2.0, 0.0),
        Tile::Sewers => (8.0, 2.0, 0.0),
        Tile::DirtyWater => (6.0, 3.0, 0.0),
        Tile::ChairBack => (5.0, 3.0, 1.0),
        Tile::Table1 => (4.0, 4.0, 1.0),
        Tile::Table2 => (3.0, 4.0, 1.0),
        Tile::Table3 => (2.0, 4.0, 1.0),
    }
}

pub fn is_a_door(tile: &Tile) -> bool {
    match tile {
        Tile::Door
        | Tile::LatDoor1
        | Tile::LatDoor2
        | Tile::DoorOpen0
        | Tile::DoorOpen1
        | Tile::DoorOpen2
        | Tile::DoorOpen3
        | Tile::Doorrev => true,
        _ => false,
    }
}
