use super::*;
use crate::id::Id;
use crate::item::{Item, ItemKind, Quality};
use crate::item_form::{Field, ItemForm, Refused, RollRequest, choices, fields, give_form_to};
use crate::ranged::Tangle;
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

// The rules (traps plan PR 2).

fn set(device: Device, at: TrapAt, setter: Setter) -> SetTrap {
    SetTrap::new(
        id(1),
        TrapPiece::Device(device),
        at,
        Quality::Common,
        setter,
    )
}

fn ground(device: Device) -> SetTrap {
    set(device, TrapAt::Cell { x: 0, y: 0 }, Setter::Site)
}

fn walker(grams: u32) -> Passer {
    Passer {
        grams,
        levitating: false,
        knows: false,
        player: false,
    }
}

#[test]
fn heavy_enough_sets_off_and_levitating_passes_over() {
    let pit = ground(Device::Pit { spikes: false });
    assert!(!pit.sets_off(Cause::Enters(walker(400)), true));
    assert!(pit.sets_off(Cause::Enters(walker(70_000)), true));
    let floating = Passer {
        levitating: true,
        ..walker(70_000)
    };
    assert!(!pit.sets_off(Cause::Enters(floating), true));
    // A line catches the levitating: only what is stepped on is passed over.
    assert!(ground(Device::Alarm).sets_off(Cause::Enters(floating), true));
    assert!(!pit.sets_off(Cause::Enters(walker(70_000)), false));
}

#[test]
fn knowing_passes_snares_and_alarms_only() {
    let knows = Passer {
        knows: true,
        ..walker(70_000)
    };
    assert!(!ground(Device::Snare).sets_off(Cause::Enters(knows), true));
    assert!(!ground(Device::Alarm).sets_off(Cause::Enters(knows), true));
    assert!(ground(Device::Spikes).sets_off(Cause::Enters(knows), true));
}

#[test]
fn a_characters_trap_never_catches_a_player() {
    let mine = set(
        Device::Snare,
        TrapAt::Cell { x: 0, y: 0 },
        Setter::Character(id(9)),
    );
    let player = Passer {
        player: true,
        ..walker(70_000)
    };
    assert!(!mine.sets_off(Cause::Enters(player), true));
    assert!(mine.sets_off(Cause::Enters(walker(70_000)), true));
    assert!(ground(Device::Snare).sets_off(Cause::Enters(player), true));
    let door = set(
        Device::Needle,
        TrapAt::Door { x: 0, y: 0 },
        Setter::Character(id(9)),
    );
    assert!(!door.sets_off(Cause::Opens { player: true }, true));
    assert!(door.sets_off(Cause::Opens { player: false }, true));
}

#[test]
fn only_its_own_trigger_sets_it_off() {
    let oil = ground(Device::Flaming(Fuel::Oil));
    assert!(oil.sets_off(Cause::Fire, true));
    assert!(!oil.sets_off(Cause::Enters(walker(70_000)), true));
    assert!(!ground(Device::Spikes).sets_off(Cause::Fire, true));
    let chest = set(Device::Gas, TrapAt::Chest { x: 0, y: 0 }, Setter::Site);
    assert!(chest.sets_off(Cause::Opens { player: true }, true));
    assert!(!chest.sets_off(Cause::Enters(walker(70_000)), true));
}

#[test]
fn a_sequence_fires_step_by_step_and_stops_at_a_trap_not_ready() {
    let (a, b, c, d) = (id(1), id(2), id(3), id(4));
    let links = |next: &[Id]| Links {
        next: next.to_vec(),
    };
    let (la, lb, lc) = (links(&[b, c]), links(&[d]), links(&[d]));
    let next_of = |trap: Id| match trap {
        t if t == a => Some(&la),
        t if t == b => Some(&lb),
        t if t == c => Some(&lc),
        _ => None,
    };
    let all = firing(a, next_of, |_| true);
    let times: Vec<_> = all.iter().map(|f| (f.trap, f.after_ms)).collect();
    assert_eq!(
        times,
        [(a, 0), (b, STEP_MS), (c, STEP_MS), (d, 2 * STEP_MS)]
    );
    // b is safe: it doesn't go off, nor set off d through itself; c still does.
    let some = firing(a, next_of, |trap| trap != b);
    let ids: Vec<_> = some.iter().map(|f| f.trap).collect();
    assert_eq!(ids, [a, c, d]);
    let none = firing(a, next_of, |trap| trap != b && trap != c);
    assert_eq!(none.len(), 1);
}

#[test]
fn safeties_worked_for_a_time_or_until_undone() {
    let lever = Safety::new(SafetyKind::Lever, (1, 0));
    assert_eq!(
        lever.work(Work::Pull, Safe::Armed, 1_000),
        Ok(Safe::Until(1_000 + u64::from(HOLD_SECONDS) * 1000))
    );
    assert_eq!(
        lever.work(Work::Heat, Safe::Armed, 0),
        Err(WorkRefused::NotThatWay)
    );
    let lock = Safety::new(SafetyKind::Lock(id(5)), (0, 0));
    assert_eq!(lock.work(Work::Turn(id(5)), Safe::Armed, 0), Ok(Safe::Held));
    assert_eq!(lock.work(Work::Turn(id(5)), Safe::Held, 0), Ok(Safe::Armed));
    assert_eq!(
        lock.work(Work::Turn(id(6)), Safe::Armed, 0),
        Err(WorkRefused::WrongKey)
    );
    let heat = Safety::new(SafetyKind::HeatCatch, (0, 0));
    assert_eq!(
        heat.work(Work::Heat, Safe::Armed, 0),
        Ok(Safe::Until(u64::from(HEAT_SECONDS) * 1000))
    );
    let sky = Safety::new(SafetyKind::Sky(Sky::SunUp(0)), (0, 0));
    assert_eq!(
        sky.work(Work::Pull, Safe::Armed, 0),
        Err(WorkRefused::BySky)
    );
}

#[test]
fn the_sky_keeps_a_trap_safe_by_itself() {
    let sky = crate::celestial::Celestial::from_seed(Seed::new(7));
    let night = Sky::Hours { from: 22, to: 4 };
    assert!(night.holds(&sky, 23.5) && night.holds(&sky, 2.0) && night.holds(&sky, 24.0 + 1.0));
    assert!(!night.holds(&sky, 12.0) && !night.holds(&sky, 4.0));
    let day = Sky::Hours { from: 8, to: 18 };
    assert!(day.holds(&sky, 8.0) && !day.holds(&sky, 18.0));
    // The main sun's noon is hour 12.
    assert!(Sky::SunUp(0).holds(&sky, 12.0) && !Sky::SunDown(0).holds(&sky, 12.0));
    assert!(Sky::SunDown(0).holds(&sky, 0.0));
    assert!(!Sky::MoonUp(9).holds(&sky, 12.0) && !Sky::MoonDown(9).holds(&sky, 12.0));
    let mut trap = ground(Device::Spikes);
    trap.safety = Some(Safety::new(SafetyKind::Sky(day), (0, 0)));
    assert!(trap.is_safe_now(0, &sky, 12.0) && !trap.is_ready_now(0, &sky, 12.0));
    assert!(trap.is_ready_now(0, &sky, 20.0));
    trap.spent = true;
    assert!(!trap.is_ready_now(0, &sky, 20.0));
}

#[test]
fn every_device_does_something() {
    for device in Device::ALL {
        let s = device.sprung();
        let any = s.holds.is_some() || s.harm.is_some() || s.shoots || s.cloud || s.noise;
        assert!(any, "{device:?}");
        if let Some(harm) = s.harm {
            assert!(harm.least <= harm.most, "{device:?}");
        }
    }
    assert!(Device::Spikes.sprung().bleeds && Device::Spikes.sprung().slows.is_some());
    assert!(Device::Pit { spikes: true }.sprung().spikes.is_some());
    assert!(Device::Pit { spikes: false }.sprung().spikes.is_none());
    assert_eq!(
        Device::Pit { spikes: false }.sprung().holds,
        Some(Tangle::InPit)
    );
    assert!(Device::Trapdoor.sprung().drops && Device::Alarm.sprung().noise);
}

#[test]
fn harm_rolls_along_its_span_by_quality() {
    let spikes = Device::Spikes.sprung().harm.unwrap();
    assert_eq!(harm_of(spikes, Quality::Common, 0).milli(), spikes.least);
    assert_eq!(harm_of(spikes, Quality::Common, 999).milli(), spikes.most);
    assert!(
        harm_of(spikes, Quality::Rare, 500).milli() > harm_of(spikes, Quality::Poor, 500).milli()
    );
    let r = roll(id(1), id(2), 1_000, "harm");
    assert!(r < 1000 && r == roll(id(1), id(2), 1_000, "harm"));
}

#[test]
fn bleeding_is_half_at_first_and_falls_by_dodging_and_toughness() {
    let none = Dodge {
        dodging: 0,
        observation: 0,
        agility: 100,
    };
    assert_eq!(bleed_per_mille(none, 100), BLEED_BASE_PER_MILLE);
    let master = Dodge {
        dodging: 100,
        observation: 100,
        agility: 100,
    };
    assert!(bleed_per_mille(master, 100) < 150);
    assert_eq!(bleed_per_mille(none, 200), BLEED_BASE_PER_MILLE / 2);
    let nimble = Dodge {
        agility: 300,
        ..master
    };
    assert_eq!(
        bleed_per_mille(nimble, 100),
        BLEED_BASE_PER_MILLE * (1000 - DODGE_MOST_PER_MILLE) / 1000
    );
    let wound = trap_bleed(crate::vitals::Points(3_000), 100).unwrap();
    assert!(wound.until > wound.next && wound.next > 100);
    assert!(trap_bleed(crate::vitals::Points(100), 0).is_none());
}

#[test]
fn breaking_free_by_body_against_quality() {
    let weak = free_per_mille(Device::Snare, Quality::Common, 100, 100, 0);
    assert_eq!(weak, FREE_PER_MILLE);
    assert!(free_per_mille(Device::Snare, Quality::Common, 200, 200, 0) > weak);
    assert!(free_per_mille(Device::JawTrap, Quality::Common, 100, 100, 0) < weak);
    assert!(free_per_mille(Device::Snare, Quality::Epic, 100, 100, 0) < weak);
    let pit = Device::Pit { spikes: false };
    assert!(free_per_mille(pit, Quality::Common, 100, 100, 100) == 2 * weak);
    assert!(gets_free(Device::Snare, Quality::Common, (100, 100), 0, 0));
    assert!(!gets_free(
        Device::Snare,
        Quality::Common,
        (100, 100),
        0,
        999
    ));
}

#[test]
fn held_and_slowed_are_tangles_and_poison_only_from_coatable_harm() {
    let hold = held(Tangle::Snared, HOLD_STEP_MS, 40);
    assert_eq!(hold.source, crate::bonus::Source::Entangled(Tangle::Snared));
    assert_eq!(hold.end, Some(40 + 20));
    assert!(Tangle::Snared.holds() && Tangle::InPit.holds());
    let slow = slowed(30, 5_000, 0);
    assert_eq!(slow.source, crate::bonus::Source::Entangled(Tangle::Slowed));
    let trap = ground(Device::Spikes);
    assert!(trap.poison(crate::vitals::Points(1_000), 0).is_empty());
    assert_eq!(
        alarm_noise(crate::spot::Spot::default()).source,
        crate::noise::Source::Trap
    );
}

#[test]
fn setting_detecting_and_disarming_sums() {
    assert_eq!(set_quality(Quality::Epic, 0), Quality::Poor);
    assert_eq!(set_quality(Quality::Common, 100), Quality::Common);
    assert_eq!(set_quality(Quality::Epic, 55), Quality::Rare);
    let plain = ground(Device::Spikes);
    let mut poisoned = plain.clone();
    poisoned.coating = Some(crate::coating::Coating {
        contents: Default::default(),
        quality: Quality::Common,
        hits: 1,
    });
    assert!(poisoned.difficulty() > plain.difficulty());
    let full = crate::movement::FULL;
    let searching = find_per_mille(Look::Searching, 100, 0, plain.difficulty());
    assert_eq!(searching, crate::search::SEARCHING_PER_MILLE);
    assert_eq!(
        find_per_mille(Look::Detecting, 100, 0, plain.difficulty()),
        2 * searching
    );
    assert!(find_per_mille(Look::Passing, 100, 0, 1000) < searching);
    assert!(
        find_per_mille(Look::Detecting, 100, full, poisoned.difficulty()) < 2 * searching * 3 / 2
    );
    assert!(find_per_mille(Look::Detecting, 1000, full, 1) <= crate::search::MOST_PER_MILLE);
    let seconds = (0..10_000)
        .filter(|&s| finds_trap(id(3), 1, (4, 5), s, 100))
        .count();
    assert!((800..1200).contains(&seconds), "{seconds}");
    let novice = disarm_per_mille(0, 100, 100, 1000);
    assert_eq!(novice, DISARM_BASE as u32);
    assert!(disarm_per_mille(100, 100, 100, 1000) > novice);
    assert!(disarm_per_mille(0, 100, 100, poisoned.difficulty()) < novice);
    assert_eq!(disarm(300, 0), Disarmed::Done);
    assert_eq!(disarm(300, 400), Disarmed::Failed);
    assert_eq!(disarm(300, 900), Disarmed::SetOff);
    assert!(
        work_ms(TrapPiece::Device(Device::Deadfall)) > work_ms(TrapPiece::Device(Device::Snare))
    );
}

#[test]
fn disarming_gives_back_items_and_arrows() {
    let mut arrows = set(
        Device::ArrowTrap,
        TrapAt::Wall {
            x: 0,
            y: 0,
            wall: (0, 1),
        },
        Setter::Site,
    );
    arrows.arrows = 7;
    assert_eq!(
        arrows.given_back(),
        [
            Back::Piece(TrapPiece::Device(Device::ArrowTrap)),
            Back::Arrows(7)
        ]
    );
    assert!(ground(Device::Trapdoor).given_back().is_empty());
}
