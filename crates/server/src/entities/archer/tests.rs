//! Mobs shooting (ranged weapons plan PR 9).

use shared::creature::{CreatureKind, Size};
use shared::facing::Heading;
use shared::item::{Inventory, Item, ItemKind, Quality, StackLimits};
use shared::item_form::ItemForm;
use shared::mob::Habitat;
use shared::protocol::{ClientMessage, Landed, ServerMessage};
use shared::ranged::{Ammo, AmmoMake, Design, Head, roll_ammo, roll_design};
use shared::rng::Seed;
use shared::sheet::Attributes;

use super::super::gear::{dressed, record_of};
use super::super::tests::{CASTLE, player, run};
use super::super::{ATTACK_GAP, Doing, Mob, cells_apart};
use super::Archery;
use super::turn::TOO_NEAR;
use crate::connections::tests::TestClient;
use crate::ids::new_id;

/// A goblin with a longbow and `arrows` arrows, `apart` cells east of the
/// player along a clear row, facing them, going after them; the level's
/// other mobs gone.
pub(super) fn goblin_archer(apart: i64, arrows: u32) -> TestClient {
    goblin_carrying(apart, bow_and_arrows(arrows))
}

/// As `goblin_archer`, carrying `carrying`.
pub(super) fn goblin_carrying(apart: i64, carrying: Inventory) -> TestClient {
    let mut test = TestClient::new();
    test.send(&[CASTLE]);
    let (x, y) = test
        .client
        .visit
        .as_ref()
        .unwrap()
        .room_to_walk_east(apart + 4);
    test.send(&[ClientMessage::DevTeleport { x, y }]);
    test.client.heading = Heading::EAST;
    let me = test.client.entity_id();
    let population = test.world.populations.0.values_mut().next().unwrap();
    let mob = population.remake_for_test(0, CreatureKind::Goblin, (x + apart, y));
    mob.heading = Heading::WEST;
    mob.regear(&carrying, 0);
    mob.doing = Doing::Going {
        after: me,
        last_seen: (x, y),
        gap: ATTACK_GAP,
    };
    let keep = (mob.id, mob.home_level, mob.home);
    let site = mob.kept_with(test.client.visit.as_ref().unwrap().id());
    population.mobs.truncate(1);
    population.due.clear();
    let tick = test.world.action_clock.ticks();
    let population = test.world.populations.0.values_mut().next().unwrap();
    population.due.insert((tick, population.mobs[0].id));
    record_of(&mut test.world, site, keep).gear = Some(carrying);
    test
}

/// A goblin's longbow held, and `count` bodkin arrows.
pub(in super::super) fn bow_and_arrows(count: u32) -> Inventory {
    let mut rng = Seed::new(3).rng();
    let form = roll_design(&mut rng, Design::Longbow, Size::Small, None).expect("made");
    let mut bow = Item::new(new_id(), ItemKind::Bow);
    bow.form = Some(ItemForm::Ranged(form));
    let make = AmmoMake {
        ammo: Ammo::Arrow,
        head: Some(Head::Bodkin),
        damaged: false,
    };
    let mut arrows = Item::new(new_id(), ItemKind::Arrow);
    let ammo = roll_ammo(&mut rng, ItemKind::Arrow, Some(make), None).expect("made");
    arrows.form = Some(ItemForm::Ammo(ammo));
    arrows.count = count;
    let mut carrying = Inventory {
        creature: CreatureKind::Goblin,
        size: CreatureKind::Goblin.def().inventory,
        ..Inventory::default()
    };
    carrying.wear_new(bow).expect("held");
    if count > 0 {
        carrying
            .give(arrows, StackLimits::NONE, &mut new_id)
            .expect("room");
    }
    carrying
}

pub(super) fn the_mob(test: &TestClient) -> Mob {
    test.world.populations.0.values().next().unwrap().mobs[0].clone()
}

fn arrows_left(test: &mut TestClient) -> u32 {
    let mob = the_mob(test);
    let site = mob.kept_with(test.client.visit.as_ref().unwrap().id());
    let keep = (mob.id, mob.home_level, mob.home);
    let gear = record_of(&mut test.world, site, keep).gear.clone().unwrap();
    (gear.items.iter())
        .filter(|placed| placed.item.kind == ItemKind::Arrow)
        .map(|placed| placed.item.count())
        .sum()
}

/// What the player was told over `ticks` ticks of mobs acting.
pub(super) fn told(test: &mut TestClient, ticks: u64) -> Vec<ServerMessage> {
    let mut said = Vec::new();
    for _ in 0..ticks {
        run(test, 1);
        said.extend(std::iter::from_fn(|| test.end.receive().unwrap()));
    }
    said
}

#[test]
fn a_mob_made_with_a_bow_carries_arrows_for_it() {
    let land = Habitat::typical(shared::climate::Biome::Tundra);
    let made_at = TestClient::new().world.made_now();
    let gear = [(ItemKind::Bow, Some(Quality::Common))];
    let attributes = Attributes::default();
    let carrying = dressed(CreatureKind::Orc, &attributes, &gear, 0, made_at, &land);
    let archery = Archery::of(&carrying).expect("a bow and arrows");
    assert!(archery.left >= 10, "{}", archery.left);
}

#[test]
fn an_archer_keeps_its_distance_and_shoots() {
    let mut test = goblin_archer(9, 12);
    let start = the_mob(&test).position;
    let said = told(&mut test, 400);
    let loosed = said.iter().any(|message| {
        matches!(
            message,
            ServerMessage::AbilityLanded {
                who: Some(_),
                landed: Landed::Loosed,
                ..
            }
        )
    });
    assert!(loosed, "no shot loosed");
    assert!(arrows_left(&mut test) < 12, "no arrow taken");
    assert!(cells_apart(the_mob(&test).position, player(&test)) > TOO_NEAR);
    assert_eq!(the_mob(&test).position, start, "it walked");
}

#[test]
fn an_archer_harms_a_player_it_hits() {
    let mut test = goblin_archer(4, 24);
    let said = told(&mut test, 1200);
    let hit = said.iter().any(|message| {
        matches!(
            message,
            ServerMessage::AbilityLanded {
                who: Some(_),
                landed: Landed::Hit { .. },
                ..
            }
        )
    });
    assert!(hit, "never hit");
}

/// Whether an archer loosed a shot, by what the player was told.
fn loosed(said: &[ServerMessage]) -> bool {
    said.iter().any(|message| {
        matches!(
            message,
            ServerMessage::AbilityLanded {
                who: Some(_),
                landed: Landed::Loosed,
                ..
            }
        )
    })
}

#[test]
fn an_archer_backs_off_to_its_range_between_shots() {
    let mut test = goblin_archer(3, 12);
    let said = told(&mut test, 400);
    assert!(loosed(&said), "no shot loosed");
    let apart = cells_apart(the_mob(&test).position, player(&test));
    assert!(apart > 3, "still {apart} apart");
}

#[test]
fn an_archer_steps_back_from_someone_too_near() {
    let mut test = goblin_archer(1, 12);
    told(&mut test, 60);
    let apart = cells_apart(the_mob(&test).position, player(&test));
    assert!(apart > 1, "still {apart} apart");
}

#[test]
fn an_archer_with_nothing_left_fights_hand_to_hand() {
    let mut test = goblin_archer(4, 0);
    assert!(
        the_mob(&test)
            .archery
            .is_some_and(|archery| !archery.ready())
    );
    told(&mut test, 200);
    assert!(cells_apart(the_mob(&test).position, player(&test)) <= ATTACK_GAP);
}

#[test]
fn what_an_archer_has_left_is_found_on_its_body() {
    let mut test = goblin_archer(6, 12);
    told(&mut test, 400);
    let left = arrows_left(&mut test);
    assert!(left < 12, "no arrow taken");
    let mob = the_mob(&test);
    let visit = test.client.visit.as_ref().unwrap();
    let (place, here) = (visit.population(), visit.index());
    let site = visit.id();
    super::super::gear::bury(&mut test.world, place, here, mob.id, true);
    let found: u32 = (test.world.site(site).levels.values())
        .flat_map(|level| level.ground.values().flatten())
        .filter(|item| item.kind == ItemKind::Arrow)
        .map(Item::count)
        .sum();
    // Those it shot lie about too, unless they broke.
    assert!(found >= left, "{found} found, {left} left");
}

#[test]
fn the_range_kept_is_a_third_of_the_shot_from_four_to_eight_cells() {
    use super::turn::keep_range;
    use shared::spot::CELL_SPAN;
    assert_eq!(keep_range(0), 4);
    assert_eq!(keep_range((18 * CELL_SPAN) as u64), 6);
    assert_eq!(keep_range(u64::from(u32::MAX)), 8);
}
