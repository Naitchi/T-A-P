impl Tile {
    pub fn str_to_tile(index: &str) -> Tile {
        // usefull for the passage from seed to map. convert a str to its corresponding enum
        match index {
            "DW" => Tile::DoubleWall,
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
            "Sp2" => Tile::Spider2,
            "Sk" => Tile::Skeleton,
            "DL1" => Tile::LatDoor1,
            "DL2" => Tile::LatDoor2,
            "DO1" => Tile::DoorOpen1,
            "DO2" => Tile::DoorOpen2,
            "Chest" => Tile::Chest,
            "Sp1" => Tile::Spider1,
            "Pot" => Tile::Pot,
            "K1" => Tile::Key1,
            "K2" => Tile::Key2,
            _ => Tile::Empty,
        }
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

    pub fn is_blocking(&self) -> bool {
        // tells if the given tile is blocking or not
        match self {
            Tile::WWall1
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
            | Tile::DoubleWall => true,

            Tile::Door | Tile::Doorrev | Tile::LatDoor1 | Tile::LatDoor2 => true,

            _ => false,
        }
    }

    pub fn get_object(&self) -> Option<&'static str> {
        // convert a tile into an item (useful for grab)
        match self {
            Tile::Pot => Some("Potion"),
            Tile::Key1 => Some("Silver key"),
            Tile::Key2 => Some("Golden key"),
            _ => None,
        }
    }

    pub fn get_tile_from_object(name: &str) -> Tile {
        // convert an item into a tile (useful if dropped)
        match name {
            "Potion" => Tile::Pot,
            "Silver key" => Tile::Key1,
            "Golden key" => Tile::Key2,
            _ => Tile::Void,
        }
    }
}
