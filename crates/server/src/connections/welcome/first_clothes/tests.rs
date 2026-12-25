use shared::creature::{CreatureKind, Location};
use shared::id::Id;
use shared::item_form::try_make_item;
use shared::rng::Seed;
use shared::wear::Fit;
use shared::world::WorldSeed;

use super::*;

fn made() -> MadeAt {
    MadeAt {
        world: WorldSeed::new(1).id(),
        minute: 0,
    }
}

fn peoples() -> Vec<CreatureKind> {
    (CreatureKind::ALL.into_iter())
        .filter(|kind| kind.def().playable)
        .collect()
}

fn dressed(kind: CreatureKind) -> Inventory {
    let mut inventory = Inventory {
        creature: kind,
        ..Inventory::default()
    };
    give_first_clothes(&mut inventory, made());
    inventory
}

/// Many times over, as the cut is rolled: each piece goes on a body already
/// wearing those before it, at its own size, and nothing is left in the pack.
#[test]
fn every_people_starts_in_clothes_that_fit() {
    for kind in peoples() {
        for _ in 0..50 {
            let inventory = dressed(kind);
            assert!(inventory.worn.len() >= 3, "{kind:?} has too little on");
            assert!(inventory.items.is_empty(), "{kind:?}");
            let mut putting_on = Inventory {
                creature: kind,
                ..Inventory::default()
            };
            for item in inventory.worn {
                assert_eq!(
                    putting_on.check_wear_new(&item),
                    Ok(Fit::Exact),
                    "{kind:?}'s {:?}",
                    item.kind
                );
                assert_eq!(item.quality, Some(Quality::Common));
                assert!(!item.holds_inns(), "their own, not The Way Inn's");
                putting_on.worn.push(item);
            }
        }
    }
}

/// Asked for what can't be made, a piece would quietly come out another.
#[test]
fn every_piece_comes_in_its_cloth_and_colour() {
    for people in peoples() {
        for piece in outfit(people) {
            let kind = piece.0;
            let order = ItemOrder {
                request: request(piece),
                ..ItemOrder::plain(kind, Quality::Common)
            };
            for seed in 0..200 {
                let (id, new_id) = (Id::for_test(1), &mut crate::ids::new_id);
                let made = try_make_item(&order, people, id, Seed::new(seed), None, new_id);
                assert!(made.is_ok(), "{people:?}'s {kind:?}: {made:?}");
            }
        }
    }
}

#[test]
fn each_peoples_outfit_is_its_own() {
    let peoples = peoples();
    assert_eq!(peoples.len(), 10);
    for (at, &kind) in peoples.iter().enumerate() {
        assert!(
            peoples[..at]
                .iter()
                .all(|&other| outfit(other) != outfit(kind))
        );
        // Legs covered, and the feet of whoever can wear shoes.
        let inventory = dressed(kind);
        let covers =
            |place| (inventory.worn.iter()).any(|item| item.worn_locations().contains(&place));
        assert!(
            covers(Location::Waist) && covers(Location::Legs),
            "{kind:?}"
        );
    }
}

#[test]
fn shirts_end_at_the_hip() {
    use shared::item_form::ItemForm;
    use shared::underclothes::{Garment, Length};
    for kind in peoples() {
        for item in dressed(kind).worn {
            if let Some(ItemForm::Under(under)) = &item.form
                && let Garment::Shirt(shirt) = &under.garment
            {
                assert_eq!(shirt.length, Length::Hip, "{kind:?}");
            }
        }
    }
}

#[test]
fn clothes_are_given_once() {
    let mut inventory = dressed(CreatureKind::Dwarf);
    inventory.worn.clear();
    give_first_clothes(&mut inventory, made());
    assert!(inventory.worn.is_empty());
}
