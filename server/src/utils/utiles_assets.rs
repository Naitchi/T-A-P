use shared::{
    characters_enum::Characters, protocol::ProtocolError, tiles_enum::Tile,
};

pub fn get_character_for_pnj(pnj_type: &str) -> Characters {
    match pnj_type {
        "old_man" => Characters::PnjOldMan,
        "merchant" => Characters::PnjHoodCharacter,
        "priest" => Characters::PnjPriest,
        "skull" => Characters::PnjBlueSkull,
        "death" => Characters::PnjSquelettonSickle,
        "zombie" => Characters::PnjZombie,
        "zombie1" => Characters::PnjZombie,
        "zombie2" => Characters::PnjZombie,
        "cat" => Characters::PnjCat,
        "knight" => Characters::PnjKnightStick,
        "orc" => Characters::PnjOrc,
        "prisoner" => Characters::PnjPrisoner,
        "rock" => Characters::PnjRockHitter,
        "vampire" => Characters::PnjVampire,
        "nacked_man" => Characters::PnjNackedGuy,
        "soldier1" => Characters::PnjKnightStick,
        "soldier2" => Characters::PnjKnightStick,
        "creator" => Characters::PnjAbsoluteGuy,
        "chief" => Characters::PnjCooker,
        _ => Characters::PnjHoodCharacter,
    }
}

pub fn fill_walls(
    map_walls: &Vec<String>,
) -> Result<Vec<Vec<Vec<Tile>>>, ProtocolError> {
    // takes map object, an empty vec and fills it of corresponding tiles readed in map_walls
    let mut map_objects: Vec<Vec<Vec<Tile>>> = Vec::new();
    let mut line: usize = 0;
    let max_rows: usize = map_walls.len();
    let max_cols: usize = map_walls
        .iter()
        .map(|row| row.split_whitespace().count())
        .max()
        .unwrap_or(0);
    for row_str in map_walls {
        let mut col: usize = 0;
        let mut walls_row: Vec<Vec<Tile>> = vec![];
        for token in row_str.split_whitespace() {
            let mut cell_infos: Vec<Tile> = vec![];
            for index in token.split(',') {
                let tile_wall: Tile = str_to_tile(index)?;
                if tile_wall != Tile::Empty {
                    cell_infos.push(tile_wall)
                }
            }
            walls_row.push(cell_infos);
            col += 1;
        }
        while col < max_cols {
            walls_row.push(vec![Tile::Void]);
            col += 1;
        }

        map_objects.push(walls_row);
        line += 1;
    }
    while line < max_rows {
        map_objects.push(vec![vec![Tile::Void]; max_cols]);
        line += 1;
    }
    Ok(map_objects)
}

pub fn str_to_tile(index: &str) -> Result<Tile, ProtocolError> {
    // usefull for the passage from seed to map. convert a str to its corresponding enum
    let tile = match index {
        "WU" => Tile::WallUp,
        "WB" => Tile::WallSub,
        "WE" => Tile::WallEnd,
        "WC" => Tile::WallClose,
        "PI" => Tile::Pillar,
        "FPI" => Tile::FlipPillar,
        "WD" => Tile::WallDiag,
        "SWC" => Tile::SouthWallClose,
        "ASW" => Tile::AngleSouthWall,
        "FAW" => Tile::FlipAngleWall,
        "DW" => Tile::DoubleWall,
        "HW" => Tile::HalfWall,
        "W" => Tile::WWall1,
        "W2" => Tile::WWall2,
        "N1" => Tile::NWall1,
        "N2" => Tile::NWall2,
        "D" => Tile::Door,
        "Dr" => Tile::Doorrev,
        "E" => Tile::EWall1,
        "E2" => Tile::EWall2,
        "SW" => Tile::SwAngle,
        "SE" => Tile::SeAngle,
        "S" => Tile::SWall,
        "F1" => Tile::Floor1,
        "F2" => Tile::Floor2,
        "F3" => Tile::Floor3,
        "F4" => Tile::Floor4,
        "F5" => Tile::Floor5,
        "F6" => Tile::Floor6,
        "F7" => Tile::Floor7,
        "F8" => Tile::Floor8,
        "S5" => Tile::S5,
        "S4" => Tile::S4,
        "." => Tile::Void,
        "T" => Tile::NTorch,
        "Sk" => Tile::Skeleton,
        "DL1" => Tile::LatDoor1,
        "DL2" => Tile::LatDoor2,
        "DO1" => Tile::DoorOpen1,
        "DO2" => Tile::DoorOpen2,
        "Chest" => Tile::Chest,
        "TR" => Tile::Trone,
        "CU" => Tile::CarpetUp,
        "CD" => Tile::CarpetDown,
        "CL" => Tile::CarpetLeft,
        "CR" => Tile::CarpetRight,
        "RC" => Tile::RedCarpet,
        "JN" => Tile::JailN,
        "JE" => Tile::JailE,
        "JW" => Tile::JailW,
        "AH" => Tile::ArmorHelmet,
        "AC" => Tile::ArmorChest,
        "AA" => Tile::ArmorArm,
        "AL" => Tile::ArmorLegs,
        "Ax" => Tile::Axe,
        "Sw" => Tile::Sword,
        "Sh" => Tile::Shield,
        "Ar" => Tile::Armor,
        "CF" => Tile::ChairFront,
        "CS" => Tile::ChairSide,
        "CB" => Tile::ChairBack,
        "Ta" => Tile::Table,
        "B" => Tile::Bed,
        "G1" => Tile::Grass1,
        "G2" => Tile::Grass2,
        "Tre" => Tile::Tree,
        "SB" => Tile::BrickPath,
        "HC" => Tile::HouseCorner,
        "Hw" => Tile::HouseWall,
        "Gr1" => Tile::Grave1,
        "Gr2" => Tile::Grave2,
        "Gr3" => Tile::Grave3,
        "C1" => Tile::Circle1,
        "C2" => Tile::Circle2,
        "C3" => Tile::Circle3,
        "C4" => Tile::Circle4,
        "Al" => Tile::Alambic,
        "Bi" => Tile::Bibli,
        "Sp" => Tile::Spider,
        "RSp" => Tile::RevSpider,
        "Pu" => Tile::Puddle,
        "Sew" => Tile::Sewers,
        "Dw" => Tile::DirtyWater,
        "T1" => Tile::Table1,
        "T2" => Tile::Table2,
        "T3" => Tile::Table3,

        _ => {
            return Err(ProtocolError::internal(&format!(
                "Error during fill walls, index {} unknown",
                index
            )))
        }
    };
    Ok(tile)
}

pub fn activate_tile(tile: &Tile) -> Tile {
    // gives the equivalent enum of the activated tile
    match tile {
        Tile::Door => Tile::DoorOpen1,
        Tile::DoorOpen1 => Tile::Door,

        Tile::Doorrev => Tile::DoorOpen0,
        Tile::DoorOpen0 => Tile::Doorrev,

        Tile::LatDoor1 => Tile::DoorOpen2,
        Tile::DoorOpen2 => Tile::LatDoor1,

        Tile::LatDoor2 => Tile::DoorOpen3,
        Tile::DoorOpen3 => Tile::LatDoor2,

        _ => Tile::Void,
    }
}

pub fn is_blocking(tile: &Tile) -> bool {
    // tells if the given tile is blocking or not
    matches!(
        tile,
        Tile::WallUp
            | Tile::WallSub
            | Tile::WallEnd
            | Tile::WallClose
            | Tile::Pillar
            | Tile::FlipPillar
            | Tile::WallDiag
            | Tile::AngleSouthWall
            | Tile::FlipAngleWall
            | Tile::SouthWallClose
            | Tile::HalfWall
            | Tile::DoubleWall
            | Tile::WWall1
            | Tile::WWall2
            | Tile::NWall1
            | Tile::NWall2
            | Tile::SeAngle
            | Tile::SWall
            | Tile::SwAngle
            | Tile::EWall1
            | Tile::EWall2
            | Tile::S5
            | Tile::S4
            | Tile::DirtyWater
            | Tile::Bed
            | Tile::Table1
            | Tile::Table2
            | Tile::Table3
            | Tile::JailE
            | Tile::JailN
            | Tile::JailW
            | Tile::Void
            | Tile::Door
            | Tile::Doorrev
            | Tile::LatDoor1
            | Tile::LatDoor2
    )
}
