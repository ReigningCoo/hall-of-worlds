//! Making traps and hunting with them (traps plan PR 10).

use super::*;
use crate::climate::Biome;
use crate::creature::CreatureKind;
use crate::id::Id;
use crate::item::{ItemKind, Quality};
use crate::mob::{Habitat, small_game, wild_body};
use crate::rng::Seed;

#[test]
fn every_item_but_nets_gas_and_alarms_has_a_craft() {
    for kind in [ItemKind::Trap, ItemKind::TrapTrigger] {
        for piece in TrapPiece::of_kind(kind) {
            let none = matches!(
                piece,
                TrapPiece::Device(Device::Net | Device::Gas | Device::Alarm)
            );
            assert_eq!(piece.made_by().is_none(), none, "{piece:?}");
        }
    }
    let woodwork = pieces_made_by(TrapCraft::Woodwork);
    assert_eq!(
        woodwork,
        [
            TrapPiece::Device(Device::Deadfall),
            TrapPiece::Trigger(TriggerItem::PressurePlate)
        ]
    );
}

#[test]
fn a_crafts_draft_makes_only_its_own_pieces() {
    let snare = TrapPiece::Device(Device::Snare);
    let jaws = TrapPiece::Device(Device::JawTrap);
    let leather = TrapCraft::Leatherwork;
    assert_eq!(craft_piece(ItemKind::Trap, None, leather), Some(snare));
    assert_eq!(craft_piece(ItemKind::Trap, Some(jaws), leather), None);
    assert_eq!(
        craft_piece(ItemKind::Trap, None, TrapCraft::Smithing),
        Some(jaws)
    );
    // Smiths make no triggers; a snare asked as a trigger is no trigger.
    assert_eq!(
        craft_piece(ItemKind::TrapTrigger, None, TrapCraft::Smithing),
        None
    );
    assert_eq!(
        craft_piece(ItemKind::TrapTrigger, Some(snare), leather),
        None
    );
    assert!(craft_makes(ItemKind::Pan, None, leather));
    assert!(!craft_makes(ItemKind::Trap, Some(jaws), leather));
}

fn own_snare(device: Device, trapping: u8) -> SetTrap {
    let at = TrapAt::Cell { x: 3, y: 4 };
    let piece = TrapPiece::Device(device);
    let mut trap = SetTrap::own(
        Id::for_test(5),
        piece,
        at,
        Quality::Common,
        Id::for_test(9),
        0,
    );
    trap.trapping = trapping;
    trap
}

#[test]
fn snares_catch_more_with_trapping() {
    let novice = own_snare(Device::Snare, 0).catch_per_mille();
    let expert = own_snare(Device::Snare, 100).catch_per_mille();
    assert_eq!(novice, CATCH_BASE_PER_MILLE);
    assert!(expert > novice && expert <= CATCH_MOST_PER_MILLE);
    // Spikes don't hunt, nor a spent snare, nor a site's.
    assert_eq!(own_snare(Device::Spikes, 100).catch_per_mille(), 0);
    let mut spent = own_snare(Device::Snare, 100);
    spent.spent = true;
    assert_eq!(spent.catch_per_mille(), 0);
    let site = SetTrap::new(
        Id::for_test(6),
        TrapPiece::Device(Device::Snare),
        TrapAt::Cell { x: 0, y: 0 },
        Quality::Common,
        Setter::Site,
    );
    assert_eq!(site.catch_per_mille(), 0);
}

#[test]
fn small_game_is_light_and_lives_there() {
    let land = Habitat::typical(Biome::Grassland);
    let game = small_game(land, SNARE_GAME_GRAMS);
    assert!(!game.is_empty());
    assert!(game.iter().any(|&(kind, _)| kind == CreatureKind::Rabbit));
    for &(kind, weight) in &game {
        assert!(kind.def().weight <= SNARE_GAME_GRAMS, "{kind:?}");
        assert!(weight > 0);
    }
    assert!(!game.iter().any(|&(kind, _)| kind == CreatureKind::Wolf));
}

#[test]
fn a_catch_is_the_same_for_the_same_trap_and_hour() {
    let game = [(CreatureKind::Rabbit, 3), (CreatureKind::Quail, 1)];
    let trap = Id::for_test(77);
    let hours: Vec<_> = (0..2000)
        .map(|hour| caught(trap, hour, 100, &game))
        .collect();
    let again: Vec<_> = (0..2000)
        .map(|hour| caught(trap, hour, 100, &game))
        .collect();
    assert_eq!(hours, again);
    let caught_count = hours.iter().flatten().count();
    // About a tenth of the hours, mostly rabbits.
    assert!((120..280).contains(&caught_count), "{caught_count}");
    let rabbits = hours
        .iter()
        .flatten()
        .filter(|&&k| k == CreatureKind::Rabbit)
        .count();
    assert!(rabbits * 2 > caught_count);
    assert_eq!(caught(trap, 5, 0, &game), None);
    assert_eq!(caught(trap, 5, 1000, &[]), None);
    let (gender, _) = wild_body(Seed::new(3), CreatureKind::Rabbit);
    assert_ne!(gender, crate::gender::Gender::Neutral);
}

#[test]
fn shops_sell_their_own_crafts_traps() {
    use crate::shop::{sells, stock_request};
    use crate::site::BuildingKind;
    let shops = [
        (BuildingKind::Blacksmith, TrapCraft::Smithing),
        (BuildingKind::Leatherworker, TrapCraft::Leatherwork),
    ];
    for (shop, craft) in shops {
        assert!(sells(shop).iter().any(|&(kind, _)| kind == ItemKind::Trap));
        for n in 0..20 {
            let asked = stock_request(shop, ItemKind::Trap, Seed::new(n)).trap;
            assert!(asked.is_some_and(|piece| piece.made_by() == Some(craft)));
        }
    }
    let wire = stock_request(
        BuildingKind::Leatherworker,
        ItemKind::TrapTrigger,
        Seed::new(1),
    );
    assert_eq!(wire.trap, Some(TrapPiece::Trigger(TriggerItem::Tripwire)));
}
