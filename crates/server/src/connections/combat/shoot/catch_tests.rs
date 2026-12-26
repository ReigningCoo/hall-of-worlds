//! What comes back and what catches (ranged weapons plan PR 7): a boomerang
//! falling short flies back to its thrower; a net holds a dwarf, then is
//! pulled back on its line, or lies there if its thrower has gone; bolas slow
//! one.

use shared::protocol::{ServerMessage, ShotNews};
use shared::ranged::{Design, Ending, Tangle};
use shared::world::WorldSeed;

use super::hold::let_go_of_gone;
use super::tests::{archer, on_ground, run, shoot};
use crate::entities::is_tangled;
use crate::{ServerWorld, ServerWorlds};

fn place(test: &crate::connections::tests::TestClient) -> (crate::storage::SiteId, u32) {
    *test.world.populations.0.keys().next().unwrap()
}

#[test]
fn a_boomerang_falling_short_comes_back() {
    let (mut test, _) = archer(Design::Boomerang, 0);
    test.client.face(shared::facing::Heading::EAST);
    // Weak, so it falls short well before any wall.
    test.client.bonused.attributes.strength = 4;
    test.send(&[shoot(None)]);
    let said = run(&mut test, 200);
    let flights: Vec<Ending> = (said.iter())
        .filter_map(|m| match m {
            ServerMessage::Shot(ShotNews::Flying { flight, .. }) => Some(flight.ending),
            _ => None,
        })
        .collect();
    assert_eq!(flights, [Ending::Floor, Ending::Back], "out and back");
    let caught = test.client.inventory.held_launcher().is_some();
    let lying = (on_ground(&mut test).iter()).any(|item| item.kind.ranged_family().is_some());
    assert!(
        caught != lying,
        "caught, or else lying where it came back to"
    );
}

#[test]
fn a_net_holds_a_dwarf_then_is_pulled_back() {
    let (mut test, mob) = archer(Design::ThrowingNet, 2);
    let mob = mob.unwrap();
    test.send(&[shoot(Some(mob))]);
    let said = run(&mut test, 60);
    assert!(said.iter().any(|m| matches!(
        m,
        ServerMessage::Shot(ShotNews::Holds { on, .. }) if *on == mob
    )));
    let at = place(&test);
    assert!(is_tangled(&mut test.world, at, mob, Tangle::Netted));
    assert!(test.client.inventory.held_launcher().is_none(), "thrown");
    // The longest hold is 20 s; then it comes back on its line.
    let said = run(&mut test, 20 * 20 + 100);
    assert!(!is_tangled(&mut test.world, at, mob, Tangle::Netted));
    assert!(said.iter().any(|m| matches!(
        m,
        ServerMessage::Shot(ShotNews::Flying { flight, .. }) if flight.ending == Ending::Back
    )));
    assert!(
        test.client.inventory.held_launcher().is_some(),
        "back in hand"
    );
}

#[test]
fn a_net_lets_go_and_lies_there_once_its_thrower_disconnects() {
    let (mut test, mob) = archer(Design::ThrowingNet, 2);
    let mob = mob.unwrap();
    test.send(&[shoot(Some(mob))]);
    run(&mut test, 60);
    let at = place(&test);
    assert!(is_tangled(&mut test.world, at, mob, Tangle::Netted));
    let ground = test.client.visit.as_ref().unwrap().ground_site();
    let stands = (test.world.populations.0[&at].mobs.iter())
        .find(|one| one.id == mob)
        .map(|one| one.spot.cell());

    test.client.disconnect(&mut test.world);
    let world = std::mem::replace(&mut test.world, ServerWorld::new(WorldSeed::new(2)));
    let mut worlds = ServerWorlds::with_home(world);
    let_go_of_gone(std::slice::from_mut(&mut test.client), &mut worlds);
    test.world = worlds.into_home();

    assert!(!is_tangled(&mut test.world, at, mob, Tangle::Netted));
    let lying = (test.world.site(ground).levels.values())
        .flat_map(|level| level.ground.iter())
        .find(|(_, bag)| bag.iter().any(|item| item.kind.ranged_family().is_some()))
        .map(|(spot, _)| spot.cell());
    assert!(lying.is_some(), "the net is on the ground");
    assert_eq!(lying, stands, "where the dwarf stands");
}

#[test]
fn bolas_slow_a_dwarf_and_fall_at_its_feet() {
    let (mut test, mob) = archer(Design::Bolas, 2);
    let mob = mob.unwrap();
    test.send(&[shoot(Some(mob))]);
    run(&mut test, 60);
    let at = place(&test);
    assert!(is_tangled(&mut test.world, at, mob, Tangle::Slowed));
    assert!(
        on_ground(&mut test)
            .iter()
            .any(|item| item.kind.ranged_family().is_some())
    );
}
