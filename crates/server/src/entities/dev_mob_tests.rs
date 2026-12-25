//! Create Mob: mobs made to order on the player's level.

use shared::creature::CreatureKind;
use shared::item::{Item, ItemKind};
use shared::mob::BossRank;
use shared::protocol::{ClientMessage, DevMob, DevMobTool, ServerMessage};
use shared::sheet::Feeling;
use shared::site::{DevArea, DevLayout, DevMobs};

use super::tests::{player, run};
use super::{Doing, Mob};
use crate::connections::tests::TestClient;
use crate::storage::SiteId;

/// A client in an empty 32-cell Dev Area, on its stairs at (1, 16).
fn in_an_area() -> TestClient {
    let mut test = TestClient::new();
    test.send(&[ClientMessage::DevGenerateArea(DevArea {
        size: 32,
        layout: DevLayout::Empty,
        mobs: DevMobs::None,
        seed: 3,
    })]);
    test
}

fn order(x: i64, y: i64) -> DevMob {
    DevMob {
        kind: CreatureKind::Goblin,
        x,
        y,
        attitude: None,
        gear: true,
        still: false,
        void: false,
        boss: false,
        seed: 7,
    }
}

fn create(order: DevMob) -> ClientMessage {
    ClientMessage::DevMobs(DevMobTool::Create(order))
}

fn mobs(test: &TestClient) -> Vec<Mob> {
    let place = test.client.visit.as_ref().unwrap().population();
    test.world.populations.0[&place].mobs.clone()
}

#[test]
fn a_mob_is_put_where_asked_unless_someone_or_a_wall_is_there() {
    let mut test = in_an_area();
    test.send(&[create(order(5, 16))]);
    let made = mobs(&test);
    assert_eq!(made.len(), 1);
    assert_eq!(
        (made[0].kind, made[0].position),
        (CreatureKind::Goblin, (5, 16))
    );
    assert!(made[0].is_dev_made());
    // On it again, on the player, into the wall: refused.
    let here = player(&test);
    test.send(&[
        create(order(5, 16)),
        create(order(here.0, here.1)),
        create(order(-1, 16)),
    ]);
    assert_eq!(mobs(&test).len(), 1);
    test.send(&[create(order(6, 16))]);
    let numbers: Vec<_> = mobs(&test).iter().map(|mob| mob.number).collect();
    assert_ne!(numbers[0], numbers[1]);
}

#[test]
fn gear_can_be_left_off() {
    let mut test = in_an_area();
    let bare = DevMob {
        gear: false,
        ..order(5, 16)
    };
    test.send(&[create(bare)]);
    assert!(mobs(&test)[0].shown.is_empty());
}

#[test]
fn its_attitude_is_how_it_stands_with_whoever_made_it() {
    let mut test = in_an_area();
    let friendly = DevMob {
        attitude: Some(Feeling::Friendly),
        ..order(5, 16)
    };
    test.send(&[create(friendly)]);
    let character = test.client.character_id;
    let mob = &mobs(&test)[0];
    assert_eq!(
        mob.feeling(CreatureKind::Human, character.as_ref()),
        Feeling::Friendly
    );
}

#[test]
fn a_still_mob_does_nothing_and_an_angry_one_comes() {
    let mut test = in_an_area();
    let angry = DevMob {
        attitude: Some(Feeling::Unfriendly),
        ..order(5, 16)
    };
    let still = DevMob {
        still: true,
        y: 18,
        ..angry
    };
    test.send(&[create(angry), create(still)]);
    run(&mut test, 60);
    let made = mobs(&test);
    // A caster (rolled from its id) may keep its range and cast instead.
    let came = made[0].position != (5, 16) || matches!(made[0].doing, Doing::Going { .. });
    assert!(came, "the angry one came: {:?}", made[0].doing);
    assert_eq!(made[1].position, (5, 18));
    assert_eq!(made[1].doing, Doing::Idle);
}

#[test]
fn a_made_mob_killed_leaves_nothing_marked_dead() {
    let mut test = in_an_area();
    test.send(&[create(order(4, 16))]);
    let mob = mobs(&test)[0].id;
    test.send(&[ClientMessage::DevKillMob { mob }]);
    assert!(mobs(&test).is_empty());
    let id = test.client.visit.as_ref().unwrap().population().0;
    assert!(matches!(id, SiteId::DevArea(_)));
    let dead = &test.world.site(id).levels[&0].dead;
    assert!(dead.is_empty());
}

#[test]
fn not_in_the_wilderness() {
    let mut test = TestClient::new();
    test.send(&[ClientMessage::Down]);
    if test.client.visit.is_none() {
        return; // In water here: nothing to try.
    }
    let (x, y) = player(&test);
    let place = test.client.visit.as_ref().unwrap().population();
    let before = test
        .world
        .populations
        .0
        .get(&place)
        .map_or(0, |p| p.mobs.len());
    test.send(&[create(order(x + 1, y))]);
    let after = test
        .world
        .populations
        .0
        .get(&place)
        .map_or(0, |p| p.mobs.len());
    assert_eq!(before, after);
}

#[test]
fn inspecting_a_mob_in_sight_tells_what_the_server_knows() {
    let mut test = in_an_area();
    let still = DevMob {
        still: true,
        ..order(5, 16)
    };
    test.send(&[create(still)]);
    let mob = mobs(&test)[0].id;
    let answers = test.send(&[ClientMessage::DevMobs(DevMobTool::Inspect(mob))]);
    let lines = answers
        .iter()
        .find_map(|answer| match answer {
            ServerMessage::DevMobInfo { mob: about, lines } if *about == mob => Some(lines),
            _ => None,
        })
        .expect("told");
    assert!(lines[0].starts_with("Goblin"), "{lines:?}");
    assert!(lines.iter().any(|line| line == "Doing: Idle"), "{lines:?}");
    assert!(lines.iter().any(|line| line.contains("Still")), "{lines:?}");
}

#[test]
fn a_deleted_mob_goes_and_leaves_nothing() {
    let mut test = in_an_area();
    test.send(&[create(order(4, 16))]);
    let mob = mobs(&test)[0].id;
    test.send(&[ClientMessage::DevMobs(DevMobTool::Delete(mob))]);
    assert!(mobs(&test).is_empty());
    let id = test.client.visit.as_ref().unwrap().population().0;
    let level = &test.world.site(id).levels[&0];
    assert!(level.ground.is_empty(), "nothing dropped");
    assert!(test.world.kills.is_empty(), "nobody killed it");
}

#[test]
fn frozen_mobs_stay_put_until_let_go() {
    let mut test = in_an_area();
    let angry = DevMob {
        attitude: Some(Feeling::Unfriendly),
        ..order(5, 16)
    };
    test.send(&[
        create(angry),
        ClientMessage::DevMobs(DevMobTool::Freeze(true)),
    ]);
    run(&mut test, 60);
    assert_eq!(mobs(&test)[0].position, (5, 16));
    test.send(&[ClientMessage::DevMobs(DevMobTool::Freeze(false))]);
    // Let go, it steps or acts: a caster (its id is new each run) may cast
    // from where it stands.
    let id = mobs(&test)[0].id;
    let mut woke = false;
    for _ in 0..60 {
        run(&mut test, 1);
        woke |=
            mobs(&test)[0].position != (5, 16) || test.world.acted.iter().any(|one| one.who == id);
    }
    assert!(woke, "it moved or acted once let go");
}

/// Kills a void `kind` (beside an ordinary wolf) and gives back the level and
/// the dead one's id.
fn void_death(kind: CreatureKind) -> (TestClient, shared::id::Id) {
    let mut test = in_an_area();
    test.send(&[create(order(5, 16))]);
    let void = DevMob {
        kind,
        void: true,
        still: true,
        x: 3,
        ..order(5, 16)
    };
    let told = test.send(&[create(void)]).into_iter();
    let told: Vec<bool> = told
        .chain(test.send(&[]))
        .filter_map(|message| match message {
            ServerMessage::EntitySeen(look) => Some(look.void),
            _ => None,
        })
        .collect();
    assert!(told.contains(&true), "told as void");
    let mob = mobs(&test).into_iter().find(|mob| mob.void).unwrap().id;
    // Something it carries, besides its own gear.
    let visit = test.client.visit.as_ref().unwrap();
    let (site, index) = (visit.id(), visit.index());
    let level = test.world.site_mut(site).levels.entry(index).or_default();
    let knife = Item::new(shared::id::Id::for_test(9), ItemKind::Dagger);
    level.records.entry(mob).or_default().carried.push(knife);
    test.send(&[ClientMessage::DevKillMob { mob }]);
    (test, mob)
}

#[test]
fn a_dead_void_creature_leaves_only_its_body() {
    for kind in [CreatureKind::Wolf, CreatureKind::Goblin] {
        let (mut test, mob) = void_death(kind);
        let visit = test.client.visit.as_ref().unwrap();
        let level = &test.world.site(visit.id()).levels[&visit.index()];
        let body = &level.corpses[&mob];
        assert!(body.look.void, "{kind:?}");
        assert!(body.corpse.is_empty(), "{kind:?}: nothing to butcher");
        assert!(level.ground.is_empty(), "{kind:?}: nothing to loot");
        // Not gone at once as an emptied body is, but after its minute.
        let lasts = shared::butchery::BODY_LASTS_SECONDS;
        assert!(!body.gone(body.died + lasts - 1, false));
        assert!(body.gone(body.died + lasts, false));
    }
}

/// Makes a boss of a wolf, and gives back what is told, and it.
fn a_boss() -> (TestClient, Vec<ServerMessage>, Mob) {
    let mut test = in_an_area();
    let mut told = test.send(&[create(DevMob {
        kind: CreatureKind::Wolf,
        boss: true,
        still: true,
        ..order(5, 16)
    })]);
    told.extend(test.send(&[]));
    let boss = mobs(&test).pop().unwrap();
    (test, told, boss)
}

#[test]
fn a_boss_that_is_no_quests_is_stronger_and_told_as_one() {
    let (_, told, boss) = a_boss();
    let look = told.into_iter().find_map(|message| match message {
        ServerMessage::EntitySeen(look) => Some(look),
        _ => None,
    });
    let look = look.expect("told of it");
    assert_eq!((look.rank, look.boss), (Some(BossRank::Silver), None));
    // Beside the same wolf made no boss.
    let mut other = in_an_area();
    other.send(&[create(DevMob {
        kind: CreatureKind::Wolf,
        ..order(5, 16)
    })]);
    let plain = mobs(&other).pop().unwrap();
    assert_eq!(boss.rolled.strength, plain.rolled.strength + 4);
    assert!(boss.limits().health > plain.limits().health);
}

#[test]
fn a_tamed_boss_is_an_ordinary_pet_as_hurt_as_it_was() {
    use shared::companion::{CompanionKind, Stance};
    let (mut test, _, boss) = a_boss();
    let place = test.client.visit.as_ref().unwrap().population();
    let tick = test.world.action_clock.ticks();
    let most = boss.limits();
    let population = test.world.populations.0.get_mut(&place).unwrap();
    let hurt = shared::vitals::Points::whole(most.health * 3 / 4);
    population.mobs[0].vitals.hurt(hurt, most, tick, 0);
    let owner = test.client.entity_id();
    let tie = super::companion::Tie::new(owner, CompanionKind::Pet, "Bissy".into(), Stance::Follow);
    assert!(test.world.tame_in_place(place, boss.id, tie));
    let pet = mobs(&test).pop().unwrap();
    assert_eq!(pet.boss, None);
    assert!(pet.limits().health < most.health);
    let left = pet.health(tick).milli() / pet.limits().health;
    assert!(
        (200..=300).contains(&left),
        "{left} per mille of its Health"
    );
}
