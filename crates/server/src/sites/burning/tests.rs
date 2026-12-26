use shared::crafting_bench::{BenchTools, Craft};
use shared::creature::CreatureKind;
use shared::door::Side;
use shared::furniture::{Furniture, Material, Piece, Stone};
use shared::grimoire::{Grimoire, MobMagic};
use shared::protocol::{BenchAsk, ClientMessage, DevBench, DevMob, DevMobTool};
use shared::sheet::Feeling;
use shared::site::{DevArea, DevLayout, DevMobs};
use shared::vitals::{Points, Vital};

use super::*;
use crate::connections::tests::TestClient;
use crate::sites::keep_bench;

/// The Glass Furnace's middle cell.
const FIRE: (i64, i64) = (11, 16);

/// A client in an empty Dev Area at `at`, with a Glass Furnace 3 cells long
/// round `FIRE`, `lit` or cold.
fn by_a_furnace(at: (i64, i64), lit: bool) -> TestClient {
    let mut test = TestClient::new();
    test.send(&[ClientMessage::DevGenerateArea(DevArea {
        size: 32,
        layout: DevLayout::Empty,
        mobs: DevMobs::None,
        seed: 3,
    })]);
    let craft = Craft::GlassFurnace;
    let piece = Piece {
        at: (FIRE.0 - 1, FIRE.1),
        size: (3, 1),
        facing: Side::South,
        material: Material::Stone(Stone::Granite),
        furniture: Furniture::CraftingBench { craft },
    };
    test.send(&[ClientMessage::Bench(BenchAsk::Dev(DevBench {
        piece,
        tools: Vec::new(),
    }))]);
    let key = {
        let visit = test.client.visit.as_ref().unwrap();
        (visit.id, visit.index, piece.at)
    };
    let mut tools = BenchTools::new(craft);
    tools.always_lit = lit;
    keep_bench(&mut test.world, key, tools);
    crate::sites::share_furniture(std::slice::from_mut(&mut test.client), &mut test.world);
    test.send(&[ClientMessage::DevTeleport { x: at.0, y: at.1 }]);
    test
}

fn tick(test: &mut TestClient, ticks: u64) {
    for _ in 0..ticks {
        test.world.action_clock.advance(1);
        burn_standing(std::slice::from_mut(&mut test.client), &mut test.world);
    }
}

fn health(test: &TestClient) -> Points {
    let now = test.world.action_clock.ticks();
    let limits = test.client.limits(now);
    test.client.sheet.vitals.at(Vital::Health, limits, now)
}

fn create(test: &mut TestClient, (x, y): (i64, i64), still: bool) -> Id {
    test.send(&[ClientMessage::DevMobs(DevMobTool::Create(DevMob {
        kind: CreatureKind::Goblin,
        x,
        y,
        attitude: Some(Feeling::Unfriendly),
        gear: false,
        still,
        void: false,
        boss: false,
        seed: 7,
    }))]);
    mobs(test)[0].0
}

/// Each mob's id, cell and Health on the player's level.
fn mobs(test: &TestClient) -> Vec<(Id, (i64, i64), Points)> {
    let now = test.world.action_clock.ticks();
    let place = test.client.visit.as_ref().unwrap().population();
    let mobs = test.world.populations.0[&place].mobs.iter();
    mobs.map(|mob| (mob.id, mob.position, mob.health(now)))
        .collect()
}

#[test]
fn standing_in_a_lit_furnace_harms_at_once_and_each_second() {
    let mut test = by_a_furnace(FIRE, true);
    let whole = health(&test);
    tick(&mut test, 1);
    let first = health(&test);
    assert!(first < whole, "as they come onto it");
    tick(&mut test, SECOND - 1);
    assert!(health(&test) >= first, "not again within the second");
    tick(&mut test, 1);
    assert!(health(&test) < first, "a second later");
}

#[test]
fn a_cold_furnace_and_the_floor_beside_a_lit_one_harm_nobody() {
    for (at, lit) in [(FIRE, false), ((FIRE.0, FIRE.1 + 1), true)] {
        let mut test = by_a_furnace(at, lit);
        let whole = health(&test);
        tick(&mut test, 3 * SECOND);
        assert_eq!(health(&test), whole, "{at:?} lit: {lit}");
    }
}

#[test]
fn in_god_mode_nobody_burns() {
    let mut test = by_a_furnace(FIRE, true);
    test.client.god_mode = true;
    let whole = health(&test);
    tick(&mut test, 2 * SECOND);
    assert_eq!(health(&test), whole);
}

#[test]
fn a_mob_in_a_lit_furnace_burns_too_and_one_in_a_cold_one_does_not() {
    for lit in [true, false] {
        let mut test = by_a_furnace((3, 16), lit);
        create(&mut test, FIRE, true);
        let whole = mobs(&test)[0].2;
        tick(&mut test, SECOND + 1);
        let now = mobs(&test).first().map_or(Points::ZERO, |mob| mob.2);
        assert_eq!(now < whole, lit, "{now:?} of {whole:?}");
    }
}

/// The id of a goblin that knows no magic, as magic is rolled from the id.
fn no_caster_id() -> Id {
    let grimoire = Grimoire::built_in();
    (1..1000)
        .map(|n| Id::for_test(0xf12e_0000 + n))
        .find(|&id| MobMagic::of(CreatureKind::Goblin, id, &grimoire).is_none())
        .expect("such a goblin")
}

/// Whether a goblin after the player on the furnace's far side ever steps
/// into it on its way, and whether it gets there.
fn chased(lit: bool) -> (bool, bool) {
    let mut test = by_a_furnace((FIRE.0, FIRE.1 + 3), lit);
    test.client.heading = shared::facing::Heading::NORTH;
    create(&mut test, (FIRE.0, FIRE.1 - 3), false);
    // Its own id is new each run, and about one goblin in six casts: it would
    // stand still to do so, for good, as mobs' spells aren't run here.
    let id = no_caster_id();
    let place = test.client.visit.as_ref().unwrap().population();
    let population = test.world.populations.0.get_mut(&place).unwrap();
    population.mobs[0].id = id;
    let (mut through, mut there) = (false, false);
    for _ in 0..30 * SECOND {
        tick(&mut test, 1);
        crate::entities::run_mobs(std::slice::from_mut(&mut test.client), &mut test.world);
        let Some((_, cell, _)) = mobs(&test).into_iter().find(|mob| mob.0 == id) else {
            break;
        };
        through |= cell.1 == FIRE.1 && (cell.0 - FIRE.0).abs() <= 1;
        // Any longer and it may kill the player, taking them off the level.
        if cell.1 > FIRE.1 {
            there = true;
            break;
        }
    }
    (through, there)
}

#[test]
fn a_mob_goes_round_a_lit_furnace_to_reach_someone() {
    assert_eq!(chased(true), (false, true));
}
