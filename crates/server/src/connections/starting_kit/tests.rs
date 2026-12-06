//! A new character's coins, and no lantern any more.

use shared::item::{Inventory, Item, ItemKind, MadeAt, StackLimits};
use shared::world::WorldSeed;

use super::{STARTING_COPPER, give_starting_kit};

fn carried(inventory: &Inventory) -> Vec<&Item> {
    inventory.items.iter().map(|placed| &placed.item).collect()
}

#[test]
fn a_new_character_gets_no_lantern_or_oil() {
    let mut inventory = Inventory::default();
    let made_at = MadeAt {
        world: WorldSeed::new(1).id(),
        minute: 0,
    };
    give_starting_kit(&mut inventory, made_at, StackLimits::default());
    let items = carried(&inventory);
    assert!(items.iter().all(|item| item.lantern().is_none()));
    assert!(items.iter().all(|item| item.kind != ItemKind::Bottle));
}

#[test]
fn a_new_character_gets_a_gold_coin() {
    let mut inventory = Inventory::default();
    let made_at = MadeAt {
        world: WorldSeed::new(1).id(),
        minute: 0,
    };
    give_starting_kit(&mut inventory, made_at, StackLimits::default());
    let gold: Vec<_> = carried(&inventory)
        .into_iter()
        .filter(|item| item.kind == ItemKind::GoldCoin)
        .collect();
    assert_eq!(gold.len(), 1);
    assert_eq!(gold[0].count(), 1);
    assert_eq!(STARTING_COPPER, 10_000);
}
