use super::*;
use crate::item::{ItemKind, Quality};

/// What `shop` makes of a new `kind` with this id.
fn stocked(shop: BuildingKind, kind: ItemKind, n: u128) -> Item {
    let mut item = Item {
        quality: Some(Quality::Common),
        ..Item::new(Id::for_test(n), kind)
    };
    let mut next = 1000;
    give_stock_form(shop, &mut item, &mut || {
        next += 1;
        Id::for_test(next)
    })
    .expect("a shop asks only for what can be made");
    item
}

fn is_tool(item: &Item) -> bool {
    matches!(&item.form, Some(ItemForm::Blunt(form)) if form.is_tool())
}

#[test]
fn a_blacksmiths_blunt_weapons_are_tools() {
    for &(kind, _) in super::super::sells(BuildingKind::Blacksmith) {
        if kind.blunt_family().is_none() {
            continue;
        }
        let mut names = std::collections::HashSet::new();
        for n in 1..60 {
            let item = stocked(BuildingKind::Blacksmith, kind, n);
            assert_eq!(item.kind, kind, "a tool of the family asked for");
            assert!(is_tool(&item), "{kind:?} {:?}", item.form);
            if let Some(ItemForm::Blunt(form)) = &item.form {
                names.insert(form.name());
            }
        }
        let tools = blunt::tool_names(kind.blunt_family().unwrap());
        assert_eq!(names.len(), tools.len(), "{kind:?}: every tool made");
    }
}

#[test]
fn other_shops_blunt_weapons_are_never_tools() {
    for shop in BuildingKind::ALL {
        if shop == BuildingKind::Blacksmith {
            continue;
        }
        for &(kind, _) in super::super::sells(shop) {
            if kind.blunt_family().is_none() {
                continue;
            }
            for n in 1..80 {
                let item = stocked(shop, kind, n);
                // A carpenter's hammer is woodwork's Mallet (woodwork plan PR 1).
                if shop == BuildingKind::Carpenter && kind == ItemKind::Hammer {
                    assert!(crate::woodwork::is_mallet(&item), "{n}");
                    continue;
                }
                assert!(!is_tool(&item), "{shop:?} {kind:?} {n}");
            }
        }
    }
}

#[test]
fn stock_is_the_same_each_time() {
    for kind in [ItemKind::Hammer, ItemKind::Mace, ItemKind::Bottle] {
        let shop = match kind {
            ItemKind::Bottle => BuildingKind::Herbalist,
            _ => BuildingKind::Weaponsmith,
        };
        assert_eq!(stocked(shop, kind, 7), stocked(shop, kind, 7));
    }
}
