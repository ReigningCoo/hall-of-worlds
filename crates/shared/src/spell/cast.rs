//! Casting's timing and Heal as an effect (magic plan PR 5): the wind-up
//! before the first step, the time between steps, and how much a Heal step
//! restores. Both quicken with the caster's Magic (owner, 2026-11-28): a
//! second between steps at 0%, half a second at 100%, the wind-up alike.
//! The server casts by these and tells the client the wind-up it waits.

use crate::magic::{HEAL_COST, heal_amount};
use crate::skill::{SkillId, Skills, VALUE_SCALE};
use crate::vitals::Points;

/// Energy a cast costs, as the Heal ability did: a second at normal speed.
pub const CAST_COST: u32 = HEAL_COST;

/// The wind-up before the first step lands at Magic 0%: half the cost.
pub const CAST_WIND_UP: u32 = CAST_COST / 2;

/// Real milliseconds between one step and the next at Magic 0%.
pub const STEP_MILLIS: u64 = 1000;

/// Magic's own value at or past 100%, in hundredths of a percent.
const FULL_MAGIC: u64 = 100 * VALUE_SCALE as u64;

/// The `magic` node's own value (the one `unlocked_wheres` reads), in
/// hundredths of a percent, at most 100%; 0 for a creature without skills.
fn magic_value(skills: Option<&Skills>) -> u64 {
    let Some(skills) = skills else { return 0 };
    let magic = SkillId::find("magic").expect("the skill tree has Magic");
    u64::from(skills.value(magic)).min(FULL_MAGIC)
}

/// `slowest` shortened by up to half as Magic goes from 0% to 100%.
fn quickened(slowest: u64, skills: Option<&Skills>) -> u64 {
    slowest - slowest / 2 * magic_value(skills) / FULL_MAGIC
}

/// Real milliseconds from one step to the next after an effect step:
/// `STEP_MILLIS` at Magic 0%, half that at 100%.
pub fn step_millis(skills: Option<&Skills>) -> u64 {
    quickened(STEP_MILLIS, skills)
}

/// The wind-up's energy: `CAST_WIND_UP` at Magic 0%, half that at 100%.
pub fn cast_wind_up(skills: Option<&Skills>) -> u32 {
    quickened(u64::from(CAST_WIND_UP), skills) as u32
}

/// Real milliseconds a spell's steps wait after its wind-up, missiles'
/// flights left out (they depend on where they go): `step_millis` after
/// every effect step that has another step after it, as the server waits.
/// For the caster's bar while it is cast.
pub fn steps_millis(spell: &super::Spell, skills: Option<&Skills>) -> u64 {
    let before_last = spell.steps.len().saturating_sub(1);
    let waits = (spell.steps[..before_last].iter())
        .filter(|step| matches!(step, super::Step::Effects(_)))
        .count() as u64;
    waits * step_millis(skills)
}

/// What `count` Heals restore, by the caster's Healing: today's line
/// (`magic::heal_amount`) each, as casting it that many times.
pub fn heal_restores(count: u32, skills: Option<&Skills>) -> Points {
    Points(heal_amount(skills).milli().saturating_mul(count))
}
