//! Casting's timing (owner, 2026-11-28): what a where carries lands on the
//! same tick as the where, with its harm, after a missile as it lands; only
//! after an effect step does the next where wait, and steps and the
//! wind-up quicken with Magic.

use shared::creature::CreatureKind;
use shared::protocol::{
    ClientMessage, Landed, MissileNews, ServerMessage, SpellNews, SpellbookAsk,
};
use shared::skill::{SkillId, practice_for};
use shared::spell::{Effect, Spell, SpellKey, Step, Where, step_millis};

use super::elements_tests::unlock_touch;
use super::missile_tests::four_cells_off;
use super::tests::{beside, received, run};
use crate::TICKS_PER_SECOND;
use crate::connections::tests::TestClient;

/// What the player was told, tick by tick, casting `spell` at `target`.
fn cast_by_tick(
    test: &mut TestClient,
    spell: &Spell,
    target: Option<shared::id::Id>,
) -> Vec<(u64, ServerMessage)> {
    let skills = test.client.sheet.skills.clone();
    let book = &mut test.client.sheet.spellbook;
    let _ = book.store(spell.clone(), None, Some(&skills));
    test.client.sheet.vitals.fill();
    let mut told: Vec<_> = (test.send(&[ClientMessage::Spellbook(SpellbookAsk::Cast {
        spell: SpellKey::of(spell),
        target,
    })]))
    .into_iter()
    .map(|message| (0, message))
    .collect();
    for tick in 1..120 {
        run(test, 1, false);
        told.extend(received(test).into_iter().map(|message| (tick, message)));
    }
    told
}

/// The ticks of every message `pick` matches.
fn ticks(told: &[(u64, ServerMessage)], pick: impl Fn(&ServerMessage) -> bool) -> Vec<u64> {
    (told.iter().filter(|(_, message)| pick(message)))
        .map(|(tick, _)| *tick)
        .collect()
}

fn is_where(message: &ServerMessage) -> bool {
    matches!(message, ServerMessage::Spell(SpellNews::Where(_)))
}

fn is_landed(message: &ServerMessage) -> bool {
    matches!(message, ServerMessage::Spell(SpellNews::Landed { .. }))
}

fn is_harm(message: &ServerMessage) -> bool {
    matches!(
        message,
        ServerMessage::AbilityLanded {
            landed: Landed::Hit { .. },
            ..
        }
    )
}

#[test]
fn a_touch_of_fire_harms_on_the_tick_it_is_drawn() {
    let (mut test, mob) = beside(CreatureKind::Dwarf);
    unlock_touch(&mut test);
    let spell = Spell::new(vec![
        Step::at(Where::Touch, 1),
        Step::effects(&[(Effect::Fire, 1)]),
    ]);
    let told = cast_by_tick(&mut test, &spell, Some(mob));
    let drawn = ticks(&told, is_where);
    assert_eq!(drawn.len(), 1);
    assert_eq!(ticks(&told, is_landed), drawn);
    assert_eq!(ticks(&told, is_harm), drawn);
}

#[test]
fn a_fire_missile_harms_as_it_lands() {
    let (mut test, mob) = four_cells_off();
    let spell = Spell::new(vec![
        Step::at(Where::Missile, 1),
        Step::effects(&[(Effect::Fire, 1)]),
    ]);
    let told = cast_by_tick(&mut test, &spell, Some(mob));
    let struck = ticks(&told, |message| {
        matches!(message, ServerMessage::Missile(MissileNews::Landed { .. }))
    });
    assert_eq!(struck.len(), 1);
    assert_eq!(ticks(&told, is_landed), struck);
    assert_eq!(ticks(&told, is_harm), struck);
}

#[test]
fn the_next_where_waits_only_after_an_effect_step() {
    let (mut test, mob) = beside(CreatureKind::Dwarf);
    unlock_touch(&mut test);
    let spell = Spell::new(vec![
        Step::at(Where::Touch, 1),
        Step::effects(&[(Effect::Fire, 1)]),
        Step::at(Where::Touch, 1),
        Step::effects(&[(Effect::Fire, 1)]),
    ]);
    // Cheap enough to afford: steps' costs multiply.
    let fire = Effect::Fire.skill();
    test.client.sheet.skills.practise(fire, practice_for(100));
    let told = cast_by_tick(&mut test, &spell, Some(mob));
    let drawn = ticks(&told, is_where);
    assert_eq!(ticks(&told, is_landed), drawn);
    let gap = step_millis(Some(&test.client.sheet.skills)) * TICKS_PER_SECOND as u64 / 1000;
    assert_eq!(drawn.len(), 2);
    assert_eq!(drawn[1] - drawn[0], gap);
}

/// The wind-up the player is told of, in ticks, with Magic at `percent`.
fn wind_up_at(percent: u32) -> u32 {
    let (mut test, _) = beside(CreatureKind::Dwarf);
    let magic = SkillId::find("magic").unwrap();
    test.client
        .sheet
        .skills
        .practise(magic, practice_for(percent));
    let spell = Spell::new(vec![Step::effects(&[(Effect::Heal, 1)])]);
    let told = cast_by_tick(&mut test, &spell, None);
    (told.iter())
        .find_map(|(_, message)| match message {
            ServerMessage::AbilityStarted { lands_in, .. } => Some(*lands_in),
            _ => None,
        })
        .expect("the cast began")
}

#[test]
fn the_wind_up_halves_at_full_magic() {
    let slow = wind_up_at(0);
    let quick = wind_up_at(100);
    assert!(quick < slow, "{quick} {slow}");
    assert!(quick.abs_diff(slow / 2) <= 1, "{quick} {slow}");
}

/// (`CastNews::Over` comes with `CastEnded`, from `run_casts`, which these
/// tests step past.)
#[test]
fn the_caster_hears_each_beat_as_it_resolves() {
    use shared::protocol::CastNews;
    let (mut test, mob) = beside(CreatureKind::Dwarf);
    unlock_touch(&mut test);
    let spell = Spell::new(vec![
        Step::at(Where::Touch, 1),
        Step::effects(&[(Effect::Fire, 1)]),
        Step::at(Where::Touch, 1),
        Step::effects(&[(Effect::Fire, 1)]),
    ]);
    let fire = Effect::Fire.skill();
    test.client.sheet.skills.practise(fire, practice_for(100));
    let told = cast_by_tick(&mut test, &spell, Some(mob));
    let news = |wanted: CastNews| {
        ticks(&told, move |message| {
            *message == ServerMessage::Cast(None, wanted.clone())
        })
    };
    let beats = shared::spell::beats(&spell);
    assert_eq!(news(CastNews::Begun(beats)), vec![0]);
    let drawn = ticks(&told, is_where);
    assert_eq!(news(CastNews::Beat(0)), vec![drawn[0]]);
    assert_eq!(news(CastNews::Beat(1)), vec![drawn[0]]);
    assert_eq!(news(CastNews::Beat(2)), vec![drawn[1]]);
    assert_eq!(news(CastNews::Beat(3)), vec![drawn[1]]);
}
