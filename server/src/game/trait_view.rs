use crate::game::struct_player::Entity;
use crate::game::struct_world_config::{Inventory, Quest};
use crate::game::struct_item::{BodyPart, ConsumableItem, EquipementItem, Item, ItemType};
use shared::protocol::{BodyPartView, ConsumableItemView, EntityView, EquipementItemView, InventoryView, ItemTypeView, ItemView, QuestView};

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

impl View for BodyPart {
    type StructView = BodyPartView; 
    fn get_view(&self) -> BodyPartView{
        let view = match self {
            BodyPart::Arms => BodyPartView::Arms("Arms".to_string()),
            BodyPart::Chest => BodyPartView::Arms("Chest".to_string()),
            BodyPart::Head => BodyPartView::Arms("Head".to_string()),
            BodyPart::Legs => BodyPartView::Arms("Legs".to_string()),
            BodyPart::Weapon => BodyPartView::Arms("Weapon".to_string()),
        };
        view
    }
}

impl View for ConsumableItem {
    type StructView = ConsumableItemView;
    fn get_view(&self) -> ConsumableItemView {
        ConsumableItemView { stat_mod: self.stat_mod.clone() } 
    }
}

impl View for EquipementItem {
    type StructView = EquipementItemView; 
    fn get_view(&self) -> EquipementItemView{
        EquipementItemView { body_part: self.body_part.get_view(), stat_mod: self.stat_mod.clone() } 
    }
}

impl View for ItemType {
    type StructView = ItemTypeView;
    fn get_view(&self) -> ItemTypeView {
        match self {
            ItemType::Consumable(item) => ItemTypeView::Consumable(item.get_view()),
            ItemType::Equipement(item) => ItemTypeView::Equipement(item.get_view())
        }
    }
}

impl View for Item {
    type StructView = ItemView;
    fn get_view(&self) -> ItemView {
        ItemView {
            id: self.id.clone(),
            name: self.name.clone(),
            description: self.description.clone(),
            cost: self.cost.clone(),
            item_type: self.item_type.get_view()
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
