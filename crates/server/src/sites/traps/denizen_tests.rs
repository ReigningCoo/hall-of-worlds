//! Denizens and their own traps (traps plan PR 9): which they keep off, the
//! safeties they work, and their own traps catching them only when driven in.

use shared::item::Quality;
use shared::ranged::Tangle;
use shared::trap::{Device, Safe, Safety, SafetyKind, SetTrap, Setter, TrapAt, TrapPiece};

use super::play_tests::{cave, cell, place, set, snare, trap};
use super::{denizen_traps, opened_by_mob, run_traps};
use crate::connections::tests::TestClient;
use crate::entities::is_tangled;
use crate::entities::trapped::{TrapMob, mobs_for_traps};
use crate::ids::new_id;
use crate::storage::SiteId;

/// A jaw trap: light enough for the cave's chickens to set off.
fn jaws(at: (i64, i64)) -> SetTrap {
    let piece = TrapPiece::Device(Device::JawTrap);
    SetTrap::new(new_id(), piece, cell(at), Quality::Common, Setter::Site)
}

/// The cave's first mob, and its population.
fn first_mob(test: &TestClient) -> ((SiteId, u32), TrapMob) {
    let place = place(test);
    let population = (place.site, place.index);
    let mobs = mobs_for_traps(&test.world, population);
    (population, *mobs.first().expect("a mob in the cave"))
}

/// Mob `mob` seen to come into its cell from the next one east.
fn came_in(test: &mut TestClient, population: (SiteId, u32), mob: TrapMob) {
    let away = (mob.cell.0 + 1, mob.cell.1);
    let seen = [(mob.id, away)].into_iter().collect();
    test.world.traps.mob_cells.insert(population, seen);
    run_traps(std::slice::from_mut(&mut test.client), &mut test.world);
}

#[test]
fn denizens_keep_off_their_jaw_traps_but_not_snares_or_strangers_traps() {
    let mut cave = cave();
    let (population, mob) = first_mob(&cave.test);
    let (x, y) = mob.cell;
    set(&mut cave.test, jaws((x + 2, y)));
    set(&mut cave.test, snare((x + 3, y), Setter::Site));
    let mut strangers = jaws((x + 4, y));
    strangers.setter = Setter::Character(new_id());
    set(&mut cave.test, strangers);
    let all = denizen_traps(&mut cave.test.world);
    let avoided = all[&population].avoided(mob.id, mob.grams, false);
    assert_eq!(avoided, [(x + 2, y)].into_iter().collect());
    // Floating over it, there is nothing to keep off.
    assert!(all[&population].avoided(mob.id, mob.grams, true).is_empty());
}

#[test]
fn a_denizen_driven_into_its_own_jaw_trap_is_caught() {
    let mut cave = cave();
    let (population, mob) = first_mob(&cave.test);
    set(&mut cave.test, jaws(mob.cell));
    came_in(&mut cave.test, population, mob);
    assert!(is_tangled(
        &mut cave.test.world,
        population,
        mob.id,
        Tangle::Snared
    ));
}

#[test]
fn a_denizen_pulls_its_traps_lever_and_passes() {
    let mut cave = cave();
    let (population, mob) = first_mob(&cave.test);
    let mut levered = jaws(mob.cell);
    levered.safety = Some(Safety::new(
        SafetyKind::Lever,
        (mob.cell.0 as i32, mob.cell.1 as i32),
    ));
    let id = levered.id;
    set(&mut cave.test, levered);
    let all = denizen_traps(&mut cave.test.world);
    assert!(
        all[&population]
            .avoided(mob.id, mob.grams, false)
            .is_empty()
    );
    came_in(&mut cave.test, population, mob);
    assert!(!is_tangled(
        &mut cave.test.world,
        population,
        mob.id,
        Tangle::Snared
    ));
    // Made safe for its time, for whoever follows too.
    assert!(matches!(trap(&mut cave.test, id).safe, Safe::Until(_)));
}

#[test]
fn a_stranger_opening_a_trapped_door_sets_it_off() {
    let mut cave = cave();
    let (population, mob) = first_mob(&cave.test);
    let (x, y) = mob.cell;
    let piece = TrapPiece::Device(Device::Alarm);
    let at = TrapAt::Door {
        x: x as i32,
        y: y as i32,
    };
    let alarm = SetTrap::new(new_id(), piece, at, Quality::Common, Setter::Site);
    let id = alarm.id;
    set(&mut cave.test, alarm);
    let clients = std::slice::from_mut(&mut cave.test.client);
    opened_by_mob(
        &mut cave.test.world,
        clients,
        (population, mob.cell, mob.id),
    );
    // Gone off, it resets itself a moment later.
    assert!(matches!(trap(&mut cave.test, id).safe, Safe::Until(_)));
}
