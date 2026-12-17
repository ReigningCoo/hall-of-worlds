use shared::id::Id;
use shared::item::{Item, ItemKind};

use super::*;

fn there(place: FabItemPlace) -> ItemThere {
    let item = Item::new(Id::NOBODY, ItemKind::Sword);
    ItemThere {
        id: item.id,
        place,
        copy: Some(item),
    }
}

#[test]
fn an_items_categories_follow_where_it_is() {
    let carried = item_target(there(FabItemPlace::Carried), Vec2::ZERO);
    assert!(carried.has(FabCategory::Item) && carried.has(FabCategory::Named));
    assert!(carried.has(FabCategory::OwnItem) && !carried.has(FabCategory::GroundItem));
    let ground = item_target(there(FabItemPlace::Ground), Vec2::ZERO);
    assert!(ground.has(FabCategory::GroundItem) && !ground.has(FabCategory::OwnItem));
    let shop = item_target(there(FabItemPlace::Stock(Id::NOBODY)), Vec2::ZERO);
    assert!(!shop.has(FabCategory::OwnItem) && !shop.has(FabCategory::GroundItem));
    assert!(matches!(shop.thing, FabThing::Item(_)));
    assert!(shop.item().is_some());
}
