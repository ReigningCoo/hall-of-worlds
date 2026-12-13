//! Mobs casting (mob combat abilities plan PR 4): a goblin beside a player
//! casting the grimoire's spells by the players' own steps, its Mana spent,
//! its harm reaching the player, everyone told it cast.

use shared::creature::CreatureKind;
use shared::grimoire::Grimoire;
use shared::id::Id;
use shared::protocol::{CastNews, ClientMessage, DevVitals, ServerMessage};
use shared::skill::Skills;
use shared::spell::Spell;
use shared::vitals::{Points, Vital};

use super::tests::{beside, mob_health, received};
use crate::connections::cast::run_world_mob_casts;
use crate::connections::cast::{NotCast, start_mob_cast};
use crate::connections::tests::TestClient;
use crate::storage::SiteId;

/// Every skill at the least a caster mob's Magic is (`LEAST_MAGIC_PERCENT`):
/// enough to cast, not to kill outright.
fn skilled() -> Skills {
    let mut skills = Skills::default();
    skills.set_all(shared::grimoire::LEAST_MAGIC_PERCENT);
    skills
}

fn grimoire(key: &str) -> Spell {
    (Grimoire::built_in().get(key))
        .unwrap_or_else(|| panic!("the grimoire's {key}"))
        .spell
        .clone()
}

/// The level the player and the mob are on.
fn place(test: &TestClient) -> (SiteId, u32) {
    test.client.visit.as_ref().unwrap().population()
}

/// Lets ticks go by with the mobs' spells run, and nothing else.
fn run_casts(test: &mut TestClient, ticks: u64) {
    for _ in 0..ticks {
        test.world.action_clock.advance(1);
        let world = test.client.world;
        let alone = std::slice::from_mut(&mut test.client);
        run_world_mob_casts(alone, &mut test.world, world);
    }
}

fn player_health(test: &TestClient) -> Points {
    let tick = test.world.action_clock.ticks();
    let limits = test.client.limits(tick);
    test.client.sheet.vitals.at(Vital::Health, limits, tick)
}

fn mob_mana(test: &TestClient, id: Id) -> Points {
    crate::entities::mob_caster(&test.world, place(test), id)
        .expect("the mob is there")
        .mana
}

#[test]
fn a_goblin_harms_the_player_beside_it_paying_mana() {
    let (mut test, goblin) = beside(CreatureKind::Goblin);
    let here = place(&test);
    let me = test.client.entity_id();
    let (health, mana) = (player_health(&test), mob_mana(&test, goblin));
    let spell = (grimoire("harming_touch"), skilled());
    start_mob_cast(&mut test.world, (here, goblin), spell, Some(me)).expect("it begins");
    assert!(test.world.populations.4.casting(goblin));
    let acted = test.world.acted.iter().any(|one| one.who == goblin);
    assert!(acted, "everyone who sees it sees it begin");
    run_casts(&mut test, 60);
    assert!(player_health(&test) < health, "the player was harmed");
    assert!(mob_mana(&test, goblin) < mana, "it paid for it");
    assert!(!test.world.populations.4.casting(goblin), "and it is over");
    let news: Vec<&CastNews> = (test.world.cast_news.iter())
        .filter(|(who, _)| *who == goblin)
        .map(|(_, news)| news)
        .collect();
    assert!(matches!(news.first(), Some(CastNews::Begun(_))));
    assert!(matches!(news.last(), Some(CastNews::Over)));
    let told = received(&mut test).into_iter().any(|message| {
        matches!(message, ServerMessage::AbilityLanded { who: Some(who), .. } if who == goblin)
    });
    assert!(told, "the player heard it was harmed by the goblin");
}

#[test]
fn a_goblins_spell_can_kill_the_player() {
    let (mut test, goblin) = beside(CreatureKind::Goblin);
    let here = place(&test);
    let me = test.client.entity_id();
    let tick = test.world.action_clock.ticks();
    let most = test.client.limits(tick).health;
    test.send(&[ClientMessage::DevVitals(DevVitals::Hurt(most - 1))]);
    let spell = (grimoire("harming_touch"), skilled());
    start_mob_cast(&mut test.world, (here, goblin), spell, Some(me)).expect("it begins");
    run_casts(&mut test, 60);
    let killed = (received(&mut test).iter()).any(|m| matches!(m, ServerMessage::Killed { .. }));
    assert!(killed, "a mob's spell is not spared as a player's is");
}

#[test]
fn a_hurt_goblin_mends_itself() {
    let (mut test, goblin) = beside(CreatureKind::Goblin);
    let here = place(&test);
    let tick = test.world.action_clock.ticks();
    let hurt = crate::entities::Harmer {
        id: test.client.entity_id(),
        position: (0, 0),
        kind: CreatureKind::Dwarf,
        member: None,
        struck: None,
        critical: false,
        how: shared::combat::HarmKind::Blow,
    };
    let at = (here, here.1);
    crate::entities::harm_mob(&mut test.world, at, goblin, Points::whole(3), hurt, tick);
    let before = mob_health(&test, goblin).unwrap();
    start_mob_cast(
        &mut test.world,
        (here, goblin),
        (grimoire("mend"), skilled()),
        None,
    )
    .expect("it begins");
    run_casts(&mut test, 60);
    assert!(mob_health(&test, goblin).unwrap() > before);
}

#[test]
fn a_spell_its_skills_dont_allow_is_refused() {
    let (mut test, goblin) = beside(CreatureKind::Goblin);
    let here = place(&test);
    let spell = (grimoire("harming_touch"), Skills::default());
    let refused = start_mob_cast(&mut test.world, (here, goblin), spell, None);
    assert_eq!(refused, Err(NotCast::NotAllowed));
    let gone = Id::for_test(1);
    let spell = (grimoire("mend"), skilled());
    let refused = start_mob_cast(&mut test.world, (here, gone), spell, None);
    assert_eq!(refused, Err(NotCast::NoMob));
}
