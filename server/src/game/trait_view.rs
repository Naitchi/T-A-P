use crate::game::struct_item::{
    BodyPart, ConsumableItem, CurrencyItem, EquipementItem, Item, ItemType, QuestItem,
};
use crate::game::struct_world_config::Quest;
use shared::protocol::{
    BodyPartView, ConsumableItemView, CurrencyItemView, EquipementItemView, ItemTypeView, ItemView,
    QuestItemView, QuestView,
};

pub trait View {
    type StructView;
    fn get_view(&self) -> Self::StructView;
}

impl View for Quest {
    type StructView = QuestView;
    fn get_view(&self) -> QuestView {
        QuestView {
            id: self.id.clone(),
            name: self.name.clone(),
            giver: self.giver.clone().unwrap(),
            description: self.description.clone(),
            needs: self.needs.clone(),
            succes: self.success.clone(),
        }
    }
}

impl View for BodyPart {
    type StructView = BodyPartView;
    fn get_view(&self) -> BodyPartView {
        let view = match self {
            BodyPart::Arms => BodyPartView::Arms("Arms".to_string()),
            BodyPart::Chest => BodyPartView::Chest("Chest".to_string()),
            BodyPart::Head => BodyPartView::Head("Head".to_string()),
            BodyPart::Legs => BodyPartView::Legs("Legs".to_string()),
            BodyPart::Weapon => BodyPartView::Weapon("Weapon".to_string()),
        };
        view
    }
}

impl View for ConsumableItem {
    type StructView = ConsumableItemView;
    fn get_view(&self) -> ConsumableItemView {
        ConsumableItemView {
            amont: self.amont.clone(),
            stat_mod: self.stat_mod.clone(),
        }
    }
}

impl View for EquipementItem {
    type StructView = EquipementItemView;
    fn get_view(&self) -> EquipementItemView {
        EquipementItemView {
            equiped: self.equiped.clone(),
            body_part: self.body_part.get_view(),
            stat_mod: self.stat_mod.clone(),
        }
    }
}

impl View for CurrencyItem {
    type StructView = CurrencyItemView;
    fn get_view(&self) -> CurrencyItemView {
        CurrencyItemView {
            amont: self.amont.clone(),
        }
    }
}

impl View for QuestItem {
    type StructView = QuestItemView;
    fn get_view(&self) -> QuestItemView {
        QuestItemView {
            quest_id: self.quest_id.clone(),
        }
    }
}

impl View for ItemType {
    type StructView = ItemTypeView;
    fn get_view(&self) -> ItemTypeView {
        match self {
            ItemType::Consumable(item) => ItemTypeView::Consumable(item.get_view()),
            ItemType::Equipement(item) => ItemTypeView::Equipement(item.get_view()),
            ItemType::Currency(item) => ItemTypeView::Currency(item.get_view()),
            ItemType::Special(item) => ItemTypeView::Special(item.get_view()),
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
            item_type: self.item_type.get_view(),
            pos: self.pos.clone(),
        }
    }
}

// impl View for Inventory {
//     type StructView = InventoryView;
//     fn get_view(&self) -> InventoryView {
//         let mut items_view = Vec::new();
//         for i in self.items.clone() {
//             let item_view = i.get_view();
//             items_view.push(item_view);
//         }
//         InventoryView {
//             size: self.size,
//             items: items_view,
//         }
//     }
// }
