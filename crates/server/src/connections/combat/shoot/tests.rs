//! Ranged Attack on the server (ranged weapons plan PR 5): an arrow loosed
//! at a dwarf flies, hits it and stays in it until it dies; one loosed at
//! nobody falls to the ground; a thrown club leaves the hand; nothing is shot
//! in The Way Inn.

use shared::ability::Ability;
use shared::creature::{CreatureKind, Size};
use shared::facing::Heading;
use shared::id::Id;
use shared::item::{Item, ItemKind, StackLimits};
use shared::item_form::{ItemForm, Limits, give_commission};
use shared::poi::PoiKind;
use shared::protocol::{ClientMessage, Landed, ServerMessage, ShotNews};
use shared::ranged::{Ammo, AmmoMake, Design, Head, HeldLauncher, roll_ammo, roll_design};
use shared::rng::Seed;
use shared::skill::{SkillId, practice_for};

use crate::connections::combat::land_ability;
use crate::connections::messages::act;
use crate::connections::tests::TestClient;
use crate::ids::new_id;

/// A player in a castle holding `design`, with a sheaf of arrows, skilled
/// with it; a dwarf `off` cells east (none for 0).
pub(in crate::connections::combat) fn archer(design: Design, off: i64) -> (TestClient, Option<Id>) {
    let (mut test, mob) = placed(off);
    arm(&mut test, design);
    (test, mob)
}

/// A player in a castle, holding nothing yet; a dwarf `off` cells east
/// (none for 0).
fn placed(off: i64) -> (TestClient, Option<Id>) {
    let mut test = TestClient::new();
    test.send(&[ClientMessage::DevEnterSite {
        kind: PoiKind::Castle,
        seed: 7,
        level: 0,
        ruin: 0,
    }]);
    let (x, y) = test.client.visit.as_ref().unwrap().room_to_walk_east(4);
    test.send(&[ClientMessage::DevTeleport { x, y }]);
    let mob = (off > 0).then(|| {
        let population = test.world.populations.0.values_mut().next().unwrap();
        population
            .remake_for_test(0, CreatureKind::Dwarf, (x + off, y))
            .id
    });
    (test, mob)
}

/// Gives the player `design` held, a sheaf of arrows, and full skill with it.
pub(in crate::connections::combat) fn arm(test: &mut TestClient, design: Design) {
    let mut rng = Seed::new(3).rng();
    let form = roll_design(&mut rng, design, Size::Medium, None).expect("made");
    let skill = form.skill().expect("a skill");
    let mut weapon = Item::new(new_id(), form.family().kind());
    weapon.form = Some(ItemForm::Ranged(form));
    arm_with(test, weapon, skill);
}

/// Gives the player the blunt weapon `name` held (a knobkerrie: thrown, blunt
/// weapons plan PR 4), a sheaf of arrows, and full skill throwing it.
fn arm_blunt(test: &mut TestClient, name: &str) {
    let mut weapon = Item::new(new_id(), ItemKind::Club);
    let made = give_commission(&mut weapon, name, Size::Medium, &Limits::NONE);
    assert!(made, "a {name}");
    let held = HeldLauncher::of(&weapon).expect("thrown");
    let skill = held.skill().expect("a skill");
    arm_with(test, weapon, skill);
}

/// Gives the player `weapon` held, a sheaf of arrows, and full `skill`.
fn arm_with(test: &mut TestClient, weapon: Item, skill: SkillId) {
    let mut rng = Seed::new(3).rng();
    let make = AmmoMake {
        ammo: Ammo::Arrow,
        head: Some(Head::Bodkin),
        damaged: false,
    };
    let mut arrows = Item::new(new_id(), ItemKind::Arrow);
    arrows.form = Some(ItemForm::Ammo(
        roll_ammo(&mut rng, ItemKind::Arrow, Some(make), None).expect("made"),
    ));
    arrows.count = 24;
    let held = weapon.id;
    let inventory = &mut test.client.inventory;
    for item in [weapon, arrows] {
        inventory
            .give(item, StackLimits::NONE, &mut new_id)
            .expect("room");
    }
    inventory.wear(held).expect("held");
    test.client.sheet.skills.practise(skill, practice_for(100));
    test.client.send_inventory();
}

/// Lets ticks go by, shots flying, and what was said.
pub(in crate::connections::combat) fn run(test: &mut TestClient, ticks: u64) -> Vec<ServerMessage> {
    let mut said = Vec::new();
    for _ in 0..ticks {
        test.world.action_clock.advance(1);
        land_ability(&mut test.client, &mut test.world);
        act(&mut test.client, &mut test.world, 6);
        let alone = std::slice::from_mut(&mut test.client);
        let world = alone[0].world;
        super::fly_due(alone, 0, &mut test.world, world);
        super::hold::keep_holds(alone, 0, &mut test.world, world);
        said.extend(std::iter::from_fn(|| test.end.receive().unwrap()));
    }
    said
}

pub(in crate::connections::combat) fn shoot(target: Option<Id>) -> ClientMessage {
    ClientMessage::UseAbility {
        ability: Ability::RangedAttack,
        target,
    }
}

fn arrows_carried(test: &TestClient) -> u32 {
    (test.client.inventory.items.iter())
        .filter(|placed| placed.item.kind == ItemKind::Arrow)
        .map(|placed| placed.item.count())
        .sum()
}

/// Every item lying on the ground of any level.
pub(in crate::connections::combat) fn on_ground(test: &mut TestClient) -> Vec<Item> {
    let site = test.client.visit.as_ref().unwrap().ground_site();
    (test.world.site(site).levels.values())
        .flat_map(|level| level.ground.values().flatten())
        .cloned()
        .collect()
}

fn mob_health(test: &TestClient, id: Id) -> Option<shared::vitals::Points> {
    let tick = test.world.action_clock.ticks();
    (test.world.populations.0.values())
        .flat_map(|population| &population.mobs)
        .find(|mob| mob.id == id)
        .map(|mob| mob.health(tick))
}

#[test]
fn an_arrow_flies_into_a_dwarf_and_is_found_when_it_dies() {
    let (mut test, mob) = archer(Design::Longbow, 3);
    let mob = mob.unwrap();
    assert!(test.client.sheet.abilities.knows(Ability::RangedAttack));
    let full = mob_health(&test, mob).unwrap();
    let answers = test.send(&[shoot(Some(mob))]);
    assert!(answers.iter().any(|message| matches!(
        message,
        ServerMessage::AbilityStarted { ability: Ability::RangedAttack, lands_in, ready_in, .. }
            if lands_in < ready_in
    )));
    let said = run(&mut test, 120);
    assert!(
        said.iter()
            .any(|m| matches!(m, ServerMessage::Shot(ShotNews::Flying { .. })))
    );
    let landed = said.iter().find_map(|m| match m {
        ServerMessage::Shot(ShotNews::Landed { on, left, .. }) => Some((*on, *left)),
        _ => None,
    });
    assert_eq!(landed, Some((Some(mob), true)), "it met the dwarf");
    assert!(said.iter().any(|m| matches!(
        m,
        ServerMessage::AbilityLanded { target: Some(t), landed: Landed::Hit { .. }, .. } if *t == mob
    )));
    let health = mob_health(&test, mob);
    assert!(health.is_none_or(|health| health < full));
    assert_eq!(arrows_carried(&test), 23, "one arrow gone");
    if health.is_some() {
        let arrows = |test: &mut TestClient| {
            on_ground(test)
                .iter()
                .any(|item| item.kind == ItemKind::Arrow)
        };
        assert!(!arrows(&mut test), "the arrow is in the dwarf");
        crate::entities::kill(&mut test.client, &mut test.world, mob).expect("killed");
    }
    assert!(
        on_ground(&mut test)
            .iter()
            .any(|item| item.kind == ItemKind::Arrow)
    );
}

#[test]
fn an_arrow_at_nobody_falls_to_the_ground() {
    let (mut test, _) = archer(Design::Longbow, 0);
    test.client.face(Heading::EAST);
    test.send(&[shoot(None)]);
    let said = run(&mut test, 200);
    assert!(
        said.iter()
            .any(|m| matches!(m, ServerMessage::Shot(ShotNews::Landed { on: None, .. })))
    );
    assert_eq!(arrows_carried(&test), 23);
    assert!(
        on_ground(&mut test)
            .iter()
            .any(|item| item.kind == ItemKind::Arrow)
    );
}

#[test]
fn a_thrown_club_leaves_the_hand() {
    let (mut test, mob) = placed(2);
    arm_blunt(&mut test, "Knobkerrie");
    test.send(&[shoot(mob)]);
    let said = run(&mut test, 120);
    assert!(
        said.iter()
            .any(|m| matches!(m, ServerMessage::Shot(ShotNews::Landed { .. })))
    );
    assert!(test.client.inventory.held_launcher().is_none(), "thrown");
    assert_eq!(arrows_carried(&test), 24, "a club takes no arrows");
    assert!(
        on_ground(&mut test)
            .iter()
            .any(|item| item.kind == ItemKind::Club)
    );
}

#[test]
fn nothing_is_shot_in_the_way_inn() {
    let mut test = TestClient::new();
    test.send(&[ClientMessage::DevToInn]);
    arm(&mut test, Design::Longbow);
    let answers = test.send(&[shoot(None)]);
    assert!(
        !answers
            .iter()
            .any(|m| matches!(m, ServerMessage::AbilityStarted { .. }))
    );
    run(&mut test, 60);
    assert_eq!(arrows_carried(&test), 24);
}
