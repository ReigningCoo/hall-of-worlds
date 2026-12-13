use super::*;
use crate::id::Id;
use crate::item::{Item, ItemKind, Quality};
use crate::item_form::{Field, ItemForm, Refused, RollRequest, choices, fields, give_form_to};
use crate::rng::Seed;

fn id(n: u128) -> Id {
    Id::for_test(n)
}

#[test]
fn every_device_has_a_trigger_where_it_can_be_set() {
    for device in Device::ALL {
        assert!(!device.mounts().is_empty(), "{device:?}");
        for &mount in device.mounts() {
            let trigger = device.trigger(mount);
            assert_eq!(mount.is_opened(), trigger == Trigger::Open, "{device:?}");
        }
    }
    assert_eq!(
        Device::Flaming(Fuel::Oil).trigger(Mount::Ground),
        Trigger::Fire
    );
    assert_eq!(Device::Alarm.trigger(Mount::Ground), Trigger::Line);
    assert_eq!(Device::Snare.trigger(Mount::Ground), Trigger::Step);
}

#[test]
fn a_rat_sets_off_a_snare_but_not_a_pit() {
    let rat = 400;
    assert!(Device::Pit { spikes: false }.least_grams(Mount::Ground) > rat);
    assert!(Device::Snare.least_grams(Mount::Ground) > rat);
    assert!(Device::Snare.least_grams(Mount::Ground) < 1_000);
    assert_eq!(Device::Needle.least_grams(Mount::Door), 0);
}

#[test]
fn names_are_unique_and_items_left_out_of_give_item() {
    let mut names: Vec<_> = Device::ALL.iter().map(|device| device.name()).collect();
    names.extend(TriggerItem::ALL.iter().map(|trigger| trigger.name()));
    let all = names.len();
    names.sort();
    names.dedup();
    assert_eq!(names.len(), all);
    let traps = TrapPiece::of_kind(ItemKind::Trap);
    assert!(!traps.contains(&TrapPiece::Device(Device::Trapdoor)));
    assert!(traps.contains(&TrapPiece::Device(Device::Snare)));
    assert!(traps.iter().all(|piece| piece.kind() == ItemKind::Trap));
    assert_eq!(TrapPiece::of_kind(ItemKind::TrapTrigger).len(), 2);
    assert!(TrapPiece::of_kind(ItemKind::Knife).is_empty());
}

#[test]
fn give_item_makes_the_piece_asked_for() {
    assert_eq!(fields(ItemKind::Trap), &[Field::Trap]);
    let offered = choices(ItemKind::TrapTrigger, Quality::Common, &RollRequest::NONE);
    assert_eq!(offered.traps.len(), 2);
    let asked = TrapPiece::Device(Device::JawTrap);
    let request = RollRequest {
        trap: Some(asked),
        ..RollRequest::NONE
    };
    let mut item = Item::new(id(1), ItemKind::Trap);
    give_form_to(&mut item, None, Seed::new(7), &request, &mut || id(2)).unwrap();
    let Some(ItemForm::Trap(form)) = &item.form else {
        panic!("a trap's form");
    };
    assert_eq!(form.piece, asked);
    assert_eq!(item.name(), "Jaw Trap");
    // A trigger isn't a device, nor a pit an item.
    for wrong in [
        TrapPiece::Trigger(TriggerItem::Tripwire),
        TrapPiece::Device(Device::Pit { spikes: true }),
    ] {
        let request = RollRequest {
            trap: Some(wrong),
            ..RollRequest::NONE
        };
        let mut item = Item::new(id(3), ItemKind::Trap);
        let refused = give_form_to(&mut item, None, Seed::new(7), &request, &mut || id(4));
        assert_eq!(refused, Err(Refused(Field::Trap)));
    }
    // Rolled when nothing is asked.
    let mut item = Item::new(id(5), ItemKind::TrapTrigger);
    give_form_to(
        &mut item,
        None,
        Seed::new(9),
        &RollRequest::NONE,
        &mut || id(6),
    )
    .unwrap();
    assert!(matches!(item.form, Some(ItemForm::Trap(_))));
}

#[test]
fn sequences_step_in_order_without_loops_or_too_many() {
    let mut all: Vec<(Id, Links)> = (1..=10).map(|n| (id(n), Links::default())).collect();
    all[0].1.next = vec![id(2), id(3)];
    all[1].1.next = vec![id(4), id(1)];
    all[2].1.next = vec![id(4), id(5), id(6), id(7)];
    all[3].1.next = vec![id(8), id(9), id(10)];
    let next_of = |at: Id| all.iter().find(|(n, _)| *n == at).map(|(_, links)| links);
    let steps = sequence(id(1), next_of);
    assert_eq!(steps[0], vec![id(1)]);
    assert_eq!(steps[1], vec![id(2), id(3)]);
    assert_eq!(steps[2], vec![id(4), id(5), id(6), id(7)]);
    assert_eq!(steps[3], vec![id(8)]);
    assert_eq!(steps.iter().map(Vec::len).sum::<usize>(), MOST_IN_SEQUENCE);
}

#[test]
fn links_keep_to_their_limits() {
    let links = Links::default();
    let alone = [vec![id(1)]];
    assert_eq!(links.may_add((0, 0), (5, 3), id(2), &alone, 1), Ok(()));
    assert_eq!(
        links.may_add((0, 0), (6, 0), id(2), &alone, 1),
        Err(LinkRefused::TooFar)
    );
    assert_eq!(
        links.may_add((0, 0), (1, 0), id(1), &alone, 1),
        Err(LinkRefused::Loop)
    );
    assert_eq!(
        links.may_add((0, 0), (1, 0), id(2), &alone, MOST_IN_SEQUENCE),
        Err(LinkRefused::TooLong)
    );
    let full = Links {
        next: (2..2 + MOST_NEXT as u128).map(id).collect(),
    };
    assert_eq!(
        full.may_add((0, 0), (1, 0), id(99), &alone, 1),
        Err(LinkRefused::TooMany)
    );
}

#[test]
fn safeties_hold_for_their_time() {
    let lever = Safety::new(SafetyKind::Lever, (1, 2));
    assert_eq!(lever.safe_for, SafeFor::Seconds(HOLD_SECONDS));
    let heat = Safety::new(SafetyKind::HeatCatch, (1, 2));
    assert_eq!(heat.safe_for, SafeFor::Seconds(HEAT_SECONDS));
    let lock = Safety::new(SafetyKind::Lock(id(5)), (1, 2));
    assert_eq!(lock.safe_for, SafeFor::UntilUndone);
    assert!(!Safe::Armed.is_safe(0));
    assert!(Safe::Until(1_000).is_safe(999));
    assert!(!Safe::Until(1_000).is_safe(1_000));
    assert!(Safe::Held.is_safe(u64::MAX));
}

#[test]
fn players_traps_never_catch_players() {
    let at = TrapAt::Cell { x: 3, y: 4 };
    let piece = TrapPiece::Device(Device::Snare);
    let site = SetTrap::new(id(1), piece, at, Quality::Common, Setter::Site);
    let theirs = SetTrap::new(id(2), piece, at, Quality::Common, Setter::Character(id(9)));
    assert!(site.catches_players());
    assert!(!theirs.catches_players());
    assert!(site.hidden && site.is_ready(0));
    let caltrops = TrapPiece::Device(Device::Caltrops);
    assert!(!SetTrap::new(id(3), caltrops, at, Quality::Common, Setter::Site).hidden);
    let mut safe = site.clone();
    safe.safe = Safe::Held;
    assert!(!safe.is_ready(0));
    assert_eq!(at.mount(), Mount::Ground);
    assert_eq!(
        TrapAt::Wall {
            x: 1,
            y: 1,
            wall: (1, 0)
        }
        .cell(),
        (1, 1)
    );
}
