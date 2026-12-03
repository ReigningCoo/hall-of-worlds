//! Drawing a weapon from a holder hung at the belt and putting it back
//! (`draw.rs`, leatherwork plan PR 2), and what it costs.

use super::tests::{belt_sword_and_scabbard, id, rolled};
use super::*;
use crate::ability::{Ability, Learned};
use crate::energy::{drawing_cost, dressing_cost};
use crate::item::{Holder, Inventory, Item, ItemKind, Quality, Rotation, StackLimits};
use crate::item_form::ItemForm;
use crate::rng::Seed;
use crate::wear::WearAt;

const LIMITS: StackLimits = StackLimits::NONE;

/// The belt (1), the sword (2) in its scabbard (3) hung at the belt.
fn sword_hung() -> Inventory {
    let mut inventory = belt_sword_and_scabbard();
    let inside = Holder::Inside(id(3));
    inventory
        .move_item(id(2), inside, 0, 0, Rotation::None)
        .unwrap();
    inventory.tie_bag(id(3), 0).unwrap();
    inventory
}

/// As `sword_hung`, with a dagger (4) in a sheath (5) made for it, hung second.
fn sword_and_dagger_hung() -> Inventory {
    let mut inventory = sword_hung();
    let (dagger, made) = (1..)
        .map(|n| rolled(n * 31, ItemKind::Dagger))
        .find_map(|dagger| {
            let made = sheath_for(&mut Seed::new(2).rng(), &dagger, Quality::Common)?;
            Some((dagger, made))
        })
        .unwrap();
    let mut sheath = Item::new(id(5), ItemKind::Sheath);
    sheath.form = Some(ItemForm::Sheath(made));
    for item in [
        Item {
            id: id(4),
            ..dagger
        },
        sheath,
    ] {
        inventory
            .give(item, LIMITS, &mut crate::id::stand_ins())
            .unwrap();
    }
    inventory
        .move_item(id(4), Holder::Inside(id(5)), 0, 0, Rotation::None)
        .unwrap();
    inventory.tie_bag(id(5), 1).unwrap();
    inventory
}

fn held(inventory: &Inventory) -> Vec<crate::id::Id> {
    (inventory.worn.iter())
        .filter(|item| item.is_held())
        .map(|item| item.id)
        .collect()
}

#[test]
fn one_sheathed_weapon_is_drawn_then_put_back() {
    let mut inventory = sword_hung();
    assert!(inventory.may_draw());
    assert!(inventory.is_sheathed(id(2)));
    let grams = inventory.find(id(2)).unwrap().total_weight();
    let drawn = inventory.draw_weapon(false, LIMITS).unwrap();
    assert_eq!(drawn.drawn, Some(id(2)));
    assert_eq!(drawn.sheathed, None);
    assert_eq!(drawn.cost, drawing_cost(grams));
    assert_eq!(held(&inventory), vec![id(2)]);
    assert!(inventory.sheathed_in(id(3)).is_none());
    // Again: back in its scabbard, with nothing else to draw.
    let back = inventory.draw_weapon(false, LIMITS).unwrap();
    assert_eq!((back.sheathed, back.drawn), (Some(id(2)), None));
    assert_eq!(back.cost, drawing_cost(grams));
    assert!(held(&inventory).is_empty());
    assert_eq!(
        inventory.sheathed_in(id(3)).map(|item| item.id),
        Some(id(2))
    );
}

#[test]
fn two_sheathed_weapons_take_turns_in_the_hand() {
    let mut inventory = sword_and_dagger_hung();
    let order: Vec<_> = (0..4)
        .map(|_| inventory.draw_weapon(false, LIMITS).unwrap().drawn)
        .collect();
    assert_eq!(
        order,
        vec![Some(id(2)), Some(id(4)), Some(id(2)), Some(id(4))]
    );
    assert_eq!(held(&inventory), vec![id(4)]);
    assert_eq!(
        inventory.sheathed_in(id(3)).map(|item| item.id),
        Some(id(2))
    );
}

#[test]
fn nothing_to_draw_changes_nothing() {
    let mut inventory = belt_sword_and_scabbard();
    let before = inventory.clone();
    assert!(!inventory.may_draw());
    assert_eq!(
        inventory.draw_weapon(false, LIMITS),
        Err(DrawRefused::Nothing)
    );
    assert_eq!(inventory, before);
}

#[test]
fn drawing_is_quicker_than_from_a_bag_both_ways() {
    let mut sheathed = sword_hung();
    let grams = sheathed.find(id(2)).unwrap().total_weight();
    assert!(drawing_cost(grams) < dressing_cost(grams));
    // Dragged to a hand from the scabbard: the drawing cost.
    let swapped = sheathed
        .wear_swapping_at(id(2), WearAt::Usual, false, LIMITS)
        .unwrap();
    assert_eq!(swapped.cost, drawing_cost(grams));
    // Dragged back onto it: the same, while into the grid is taking it off.
    assert_eq!(
        sheathed.move_cost(id(2), Holder::Inside(id(3))),
        drawing_cost(grams)
    );
    assert_eq!(
        sheathed.move_cost(id(2), Holder::Inventory),
        dressing_cost(grams)
    );
    assert_eq!(sheathed.sheathe(id(2), id(3)), Ok(drawing_cost(grams)));
    // From the grid, as ever.
    let mut loose = belt_sword_and_scabbard();
    let swapped = loose
        .wear_swapping_at(id(2), WearAt::Usual, false, LIMITS)
        .unwrap();
    assert_eq!(swapped.cost, dressing_cost(grams));
}

#[test]
fn a_sheathed_weapon_is_shown_after_its_holder_until_drawn() {
    let mut inventory = sword_hung();
    let shown = inventory.shown();
    let at = (shown.iter()).position(|look| matches!(look.form, ItemForm::Sheath(_)));
    let weapon = &shown[at.unwrap() + 1];
    assert!(weapon.sheathed && matches!(weapon.form, ItemForm::Blade(_)));
    inventory.draw_weapon(false, LIMITS).unwrap();
    let shown = inventory.shown();
    assert!(shown.iter().all(|look| !look.sheathed));
    assert!(
        shown
            .iter()
            .any(|look| matches!(look.form, ItemForm::Blade(_)))
    );
}

#[test]
fn hanging_a_holder_teaches_draw_weapon_and_it_needs_something_to_draw() {
    let mut learned = Learned::default();
    learned.learn_from(&belt_sword_and_scabbard());
    assert!(!learned.knows(Ability::DrawWeapon), "not until hung");
    let hung = sword_hung();
    assert!(learned.learn_from(&hung));
    assert!(learned.knows(Ability::DrawWeapon));
    assert!(Ability::DrawWeapon.has_tool(&hung));
    assert!(!Ability::DrawWeapon.has_tool(&belt_sword_and_scabbard()));
}
