use serde::{Deserialize, Serialize};
use std::{collections::HashMap, hash::Hash};
use uuid::Uuid;

#[derive(Debug, Deserialize)]
pub struct WorldDefinition {
    pub locations: HashMap<String, LocationConfig>,
}

#[derive(Debug, Deserialize, Clone)]
pub struct SpawnConfig {
    pub npc_type: String,
    pub count: usize,
}

#[derive(Debug, Deserialize)]
pub struct LocationConfig {
    #[serde(default = "generate_uuid")]
    pub id: String,
    pub name: String,
    pub description: String,
    pub exits: HashMap<String, String>,
    pub seed: Vec<String>,
    pub items: Vec<String>, // item_key
    pub spawns: Vec<SpawnConfig>,
}



#[derive(Debug, Deserialize)]
pub struct NpcStats {
    pub hp: i32,

    #[serde(default)]
    pub inventory: Vec<(String, u32)>,
}

#[derive(Debug, Deserialize)]
pub struct Npc {
    pub name: String,
    pub description: String,

    #[serde(default)]
    pub dialogue: Vec<String>,

    pub stats: NpcStats,
    pub enemy: bool,

    #[serde(default)]
    pub quest: String,
}

#[derive(Debug, Deserialize)]
pub struct Quest {
    pub name: String,
    pub description: String,

    #[serde(default)]
    pub needs: Vec<(String, u32)>,

    #[serde(default)]
    pub success: Vec<(String, u32)>,
}

#[derive(Debug, Deserialize)]
pub struct QuestDefinition {
    pub name: String,
    pub description: String,

    #[serde(default)]
    pub needs: Vec<(String, u32)>,

    #[serde(default)]
    pub success: Vec<(String, u32)>,
}

#[derive(Debug, Deserialize)]
pub struct WorldConfig {
    pub world: WorldDefinition,
    pub items: HashMap<String, Item>,
    pub npcs: HashMap<String, Npc>,
    pub quests: HashMap<String, Quest>,
}

// =========================================================================
// 1. LES TRAITS (Pour le polymorphisme)
// =========================================================================

pub trait CloneBox {
    fn clone_box(&self) -> Box<dyn ItemBehavior + Send + Sync>;
}

// Implémentation automatique du clonage de la Box pour tout type éligible
impl<T> CloneBox for T
where
    T: 'static + ItemBehavior + Clone + Send + Sync,
{
    fn clone_box(&self) -> Box<dyn ItemBehavior + Send + Sync> {
        Box::new(self.clone())
    }
}

// On ajoute "+ CloneBox" ici pour lier les deux traits
#[typetag::serde(tag = "ItemBehavior")]
pub trait ItemBehavior: std::fmt::Debug + CloneBox + Send + Sync {
    fn appl_effect(&self);
    fn get_details_view(&self) -> serde_json::Value;
}

// =========================================================================
// 2. LA STRUCTURE PRINCIPALE ITEM (Sans génériques et sans Enum)
// =========================================================================

// On retire "Serialize" et "Clone" du derive automatique car le Box l'empêche
fn generate_uuid() -> String {
    Uuid::new_v4().to_string()
}
#[derive(Debug, Deserialize)] 
pub struct Item {
    #[serde(default = "generate_uuid")]
    pub id: String,
    pub name: String,
    pub description: String,
    pub cost: i32,
    pub behavior: Option<Box<dyn ItemBehavior + Send + Sync>>, 
}

// On implémente Clone manuellement en utilisant notre sous-trait CloneBox
impl Clone for Item {
    fn clone(&self) -> Self {
        let behavior =  match &self.behavior {
        Some(b) => Some(b.clone_box()),
        None => None,
        };
        Item {
            id: self.id.clone(),
            name: self.name.clone(),
            description: self.description.clone(),
            cost: self.cost,
            behavior:behavior
        }
    }
}

// On implémente Serialize manuellement pour le serveur (si besoin)
impl Serialize for Item {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        // Si le serveur a besoin de sérialiser un Item entier, on utilise sa structure de View 
        // ou on délègue. Si le serveur n'en a pas besoin, vous pouvez même supprimer cette implémentation.
        // let view = self.behavior.get_details_view();
        // let view = self.behavior
        // .as_ref()
        // .map(|b| b.get_details_view())
        // .unwrap_or(serde_json::Value::Null);
        let view = match &self.behavior {
        Some(b) => b.get_details_view(),
        None => serde_json::Value::Null, // Ou serde_json::json!({})
        };
        view.serialize(serializer)
    }
}

// =========================================================================
// 3. VOS DIFFERENTS TYPES D'ITEMS (Structures concrètes)
// =========================================================================

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct EquipementItem {
    pub stat_mod: HashMap<String, i32>,
}

#[typetag::serde(name = "equipement")] 
impl ItemBehavior for EquipementItem {
    fn appl_effect(&self) {
       // Logic d'équipement
    }

    fn get_details_view(&self) -> serde_json::Value {
        serde_json::json!({
            "stat_mod": self.stat_mod
        })
    }
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ConsumableItem {
    pub stat_mod: HashMap<String, i32>,
}

#[typetag::serde(name = "consumable")] 
impl ItemBehavior for ConsumableItem {
    fn appl_effect(&self) {
       // Logic d'utilisation de potion
    }

    fn get_details_view(&self) -> serde_json::Value {
        serde_json::json!({
            "stat_mod": self.stat_mod
        })
    }
}

// NOTE : L'enum ItemType a été supprimé car il est remplacé par Box<dyn ItemBehavior>

// =========================================================================
// 4. L'INVENTAIRE (Reste simple, propre, sans aucun <T>)
// =========================================================================

#[derive(Debug, Clone)] // On peut dériver Clone car Item implémente désormais Clone !
pub struct Inventory {
    pub size: u32,
    pub items: Vec<Item>,
}

impl Inventory {
    pub fn new(size: u32) -> Inventory {
        Inventory {
            size,
            items: Vec::new(),
        }
    }

    pub fn add_item(&mut self, item: Item) {
        self.items.push(item);
    }

    pub fn remove_item(&mut self, item_id: String) -> Result<Item, String> {
        let item_idx = self.items
            .iter()
            .position(|i| i.id == item_id) // Corrigé : on cherche généralement par i.id plutôt que i.name
            .ok_or("Err item not found\n".to_string())?;
        let item = self.items.remove(item_idx);
        Ok(item)
    }
}