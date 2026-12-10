use crate::game::struct_item::{
    BodyPart, ConsumableItem, CurrencyItem, EquipementItem, Item, ItemType,
    QuestItem,
};
use crate::game::struct_world_config::{
    HarvestQuest, KillQuest, Quest, QuestRequirements, QuestSucess, QuestType,
    Reward,
};
use shared::protocol::{
    BodyPartView, ConsumableItemView, CurrencyItemView, EquipementItemView,
    HarvestQuestView, ItemTypeView, ItemView, KillQuestView, QuestItemView,
    QuestRequirementsView, QuestSucessView, QuestTypeView, QuestView,
    RewardView,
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
            giver: self.giver.clone().unwrap_or_default(),
            description: self.description.clone(),
            quest_type: self.quest_type.get_view().clone(),
            sucess: self.sucess.get_view(),
        }
    }
}

impl View for QuestSucess {
    type StructView = QuestSucessView;
    fn get_view(&self) -> QuestSucessView {
        let mut view: Vec<RewardView> = vec![];
        for r in self.rewards.iter() {
            view.push(r.get_view());
        }
        QuestSucessView { rewards: view }
    }
}

impl View for Reward {
    type StructView = RewardView;
    fn get_view(&self) -> RewardView {
        RewardView {
            name: self.name.clone(),
            qtt: self.qtt,
        }
    }
}

impl View for QuestType {
    type StructView = QuestTypeView;
    fn get_view(&self) -> QuestTypeView {
        let view = match self {
            QuestType::Kill(kill_quest) => {
                QuestTypeView::Kill(kill_quest.get_view())
            }
            QuestType::Harvest(harvest_quest) => {
                QuestTypeView::Harvest(harvest_quest.get_view())
            }
        };
        view
    }
}

impl View for QuestRequirements {
    type StructView = QuestRequirementsView;
    fn get_view(&self) -> QuestRequirementsView {
        QuestRequirementsView {
            name: self.name.clone(),
            qtt: self.qtt,
        }
    }
}

impl View for KillQuest {
    type StructView = KillQuestView;
    fn get_view(&self) -> KillQuestView {
        let mut vec_view: Vec<QuestRequirementsView> = vec![];
        for k in self.kill.iter() {
            vec_view.push(k.get_view())
        }
        KillQuestView { kill: vec_view }
    }
}

impl View for HarvestQuest {
    type StructView = HarvestQuestView;
    fn get_view(&self) -> HarvestQuestView {
        let mut vec_view: Vec<QuestRequirementsView> = vec![];
        for k in self.harvest.iter() {
            vec_view.push(k.get_view())
        }
        HarvestQuestView { harvest: vec_view }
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
            ItemType::Consumable(item) => {
                ItemTypeView::Consumable(item.get_view())
            }
            ItemType::Equipement(item) => {
                ItemTypeView::Equipement(item.get_view())
            }
            ItemType::Currency(item) => {
                ItemTypeView::Currency(item.get_view())
            }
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
