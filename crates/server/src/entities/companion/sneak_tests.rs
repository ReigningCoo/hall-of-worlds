//! A companion sneaking with its owner: copying them while it sees them,
//! keeping what it last saw out of sight, stopping without them; and its
//! footsteps, quieter sneaking and louder in armour.

use shared::companion::{CompanionKind, Stance};
use shared::creature::CreatureKind;
use shared::dungeon::Level;
use shared::id::Id;
use shared::item::{ItemKind, Quality};
use shared::item_form::{ItemOrder, make_item};

use super::super::steps::companion_step;
use super::super::tests::{beside_a_mob, player, the_mob};
use super::super::{Mob, Spot};
use super::Tie;
use super::sneak::copy_sneaking;

/// A wolf of a player's a cell east of them, facing them, its level, and the
/// player as its mobs see them, sneaking or not.
fn with_dog(sneaking: bool) -> (Mob, Level, Spot) {
    let test = beside_a_mob(CreatureKind::Wolf, 1);
    let owner = test.client.entity_id();
    let mut dog = the_mob(&test);
    dog.companion = Some(Tie::new(
        owner,
        CompanionKind::Pet,
        "Rex".into(),
        Stance::Follow,
    ));
    let level = test
        .world
        .populations
        .0
        .values()
        .next()
        .unwrap()
        .level
        .clone();
    let position = player(&test);
    let spot = Spot {
        id: owner,
        character: None,
        kind: CreatureKind::Human,
        position,
        at: shared::spot::Spot::middle_of(position),
        scent: 100,
        member: None,
        flight: None,
        sneaking,
    };
    (dog, level, spot)
}

#[test]
fn a_companion_seeing_its_owner_sneaks_when_they_do() {
    let (mut dog, level, mut owner) = with_dog(true);
    copy_sneaking(&mut dog, &level, std::slice::from_ref(&owner));
    assert!(dog.sneaking());
    owner.sneaking = false;
    copy_sneaking(&mut dog, &level, &[owner]);
    assert!(!dog.sneaking());
}

#[test]
fn out_of_sight_it_keeps_what_it_last_saw() {
    let (mut dog, level, mut owner) = with_dog(true);
    copy_sneaking(&mut dog, &level, std::slice::from_ref(&owner));
    // Far beyond its sight, standing up.
    owner.position.0 += 1000;
    owner.at = shared::spot::Spot::middle_of(owner.position);
    owner.sneaking = false;
    copy_sneaking(&mut dog, &level, &[owner]);
    assert!(dog.sneaking());
}

#[test]
fn without_its_owner_or_knocked_out_it_stops() {
    let (mut dog, level, owner) = with_dog(true);
    copy_sneaking(&mut dog, &level, std::slice::from_ref(&owner));
    copy_sneaking(&mut dog, &level, &[]);
    assert!(!dog.sneaking());
    copy_sneaking(&mut dog, &level, std::slice::from_ref(&owner));
    dog.companion.as_mut().unwrap().out = true;
    copy_sneaking(&mut dog, &level, &[owner]);
    assert!(!dog.sneaking());
}

#[test]
fn its_steps_are_half_as_loud_sneaking_and_louder_in_armour() {
    let (mut dog, ..) = with_dog(false);
    let walking = companion_step(&dog, false, false).noise.loudness;
    assert_eq!(
        companion_step(&dog, true, false).noise.loudness,
        walking / 2
    );
    let made = companion_step(&dog, false, false);
    assert_eq!(made.by, Some(dog.id));
    let cuirass = make_item(
        &ItemOrder::plain(ItemKind::TorsoArmour, Quality::Common),
        CreatureKind::Human,
        Id::for_test(1),
        shared::rng::Seed::new(3),
        None,
        &mut || Id::for_test(2),
    );
    dog.worn.push(cuirass);
    assert!(companion_step(&dog, false, false).noise.loudness > walking);
}
