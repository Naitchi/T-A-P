use crate::game::struct_player::{ConsumableItem, Entity, Inventory, Item};
use shared::protocol::{InventoryView, ItemTypeView, ItemView, ModStatView, EntityView};


pub trait View {
    type StructView;
    fn get_view(&self) -> Self::StructView;
}



impl View for Item {
    type StructView = ItemView;
    fn get_view(&self) -> ItemView {
        ItemView {
            id: self.id.clone(),
            name: self.name.clone(),
            desc: self.desc.clone(),
            cost: self.cost.clone(),
            details: self.behavior.get_details_view()
            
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
