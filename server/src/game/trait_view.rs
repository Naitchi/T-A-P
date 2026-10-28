use crate::game::struct_player::Entity;
use crate::game::struct_player::Entity;
use crate::game::struct_world_config::{ConsumableItem, Inventory, Item, LocationConfig};
use crate::game::struct_world_config::{ConsumableItem, Inventory, Item, LocationConfig, Quest};
use shared::protocol::{EntityView, InventoryView, ItemTypeView, ItemView, ModStatView};
use shared::protocol::{EntityView, InventoryView, ItemTypeView, ItemView, ModStatView, QuestView};

pub trait View {
    type StructView;
    fn get_view(&self) -> Self::StructView;
}

impl View for Quest {
    type StructView = QuestView;
    fn get_view(&self) -> QuestView {
        let view = QuestView {
            id: self.id.clone(),
            name: self.name.clone(),
            giver: self.giver.clone().unwrap(),
            description: self.description.clone(),
            needs: self.needs.clone(),
            succes: self.success.clone(),
        };
        view
    }
}

impl View for Item {
    type StructView = ItemView;
    fn get_view(&self) -> ItemView {
        let details = match &self.behavior {
            Some(b) => b.get_details_view(),
            None => serde_json::Value::Null, // Ou serde_json::json!({}) si vous préférez un objet vide
        };
        ItemView {
            id: self.id.clone(),
            name: self.name.clone(),
            description: self.description.clone(),
            cost: self.cost.clone(),
            details: details,
        }
    }
}

impl View for Inventory {
    type StructView = InventoryView;
    fn get_view(&self) -> InventoryView {
        let mut items_view = Vec::new();
        for i in self.items.clone() {
            let item_view = i.get_view();
            items_view.push(item_view);
        }
        InventoryView {
            size: self.size.clone(),
            items: items_view,
        }
    }
}

impl View for Entity {
    type StructView = EntityView;
    fn get_view(&self) -> EntityView {
        let inv_view = self.get_inventory().get_view();
        EntityView {
            name: self.get_name(),
            coord: self.get_coord(),
            hp: self.get_hp(),
            hp_max: self.get_hp_max(),
            location: self.get_location(),
            inventory: inv_view,
            is_fighting: self.is_fighting(),
        }
    }
}
