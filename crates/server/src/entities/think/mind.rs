//! Each tick, a level's mobs sense what is about them (cheap, every one),
//! then those due think (`choose`), as the budget allows.

use std::collections::BTreeSet;

use shared::id::Id;

use super::super::brain::{Hives, judge, think_hives};
use super::super::choice::choose;
use super::super::companion::mind_follow;
use super::super::escortee::mind_escort;
use super::super::noise::Overheard;
use super::super::territory::mind_territory;
use super::super::{Doing, Mob, cells_apart};
use super::cadence::{FAR, Tier, span, wait};
use super::glance::Glance;
use super::pick::{BUDGET, pick};
use super::{Around, Category, Wake};

/// Lets every mob on a level sense, and those due think: what each chose it
/// starts doing, a mob that was at rest put in `due` to act.
pub(in crate::entities) fn mind_mobs(
    mobs: &mut [Mob],
    due: &mut BTreeSet<(u64, Id)>,
    (around, hives): (&Around, &mut Hives),
    overheard: &mut Overheard,
    tick: u64,
) {
    for mob in mobs.iter_mut().filter(|mob| !mob.still) {
        mob.thaw(tick);
        // One escorted only keeps near its quester (`escortee`); the inn's
        // folk are minded by the inn (`mind_inn_folk`).
        if mob.peaceful() {
            if mind_escort(mob, around.spots) {
                due.insert((mob.energy.ready_at(tick, mob.speed), mob.id));
            }
            continue;
        }
        // A companion knocked out senses nothing; one up keeps near its
        // owner when it has nothing else to do (`companion`).
        if !mob.knocked_out() {
            sense(mob, due, around, overheard, tick);
        }
        if mind_follow(mob, around.level, around.spots, tick) {
            due.insert((mob.energy.ready_at(tick, mob.speed), mob.id));
        }
    }
    // Each hive thinks once for all its members (`brain::think_hives`).
    let sensed = (
        around.level,
        around.creatures,
        around.behaviours,
        around.brains,
    );
    think_hives(mobs, hives, due, sensed, tick);
    let thinking = (mobs.iter().enumerate())
        .filter(|(_, mob)| !mob.still && !mob.peaceful() && !mob.knocked_out())
        .map(|(index, mob)| (index, &mob.think));
    for index in pick(thinking, tick, BUDGET) {
        think(&mut mobs[index], due, (around, hives), tick);
    }
}

/// What a mob senses every tick: noises, its territory, its foes, who is in
/// view; anything new wakes it.
fn sense(
    mob: &mut Mob,
    due: &mut BTreeSet<(u64, Id)>,
    around: &Around,
    overheard: &mut Overheard,
    tick: u64,
) {
    let Around {
        level,
        made,
        others,
        behaviours,
        ..
    } = *around;
    let at_rest = mob.doing == Doing::Idle;
    if mob.listen(level, made, (others, behaviours), tick, overheard) {
        mob.think.wake(Wake::Alarm);
        if at_rest {
            due.insert((mob.energy.ready_at(tick, mob.speed), mob.id));
        }
    }
    mind_territory(mob, level, around.spots, tick);
    mob.ways.set(behaviours.of(mob.kind));
    mob.find_foes(others, behaviours);
    mob.look_round(level, around.creatures, tick);
    mob.think.glanced(Glance::of(mob, level, around.creatures));
    let gone = (mob.target).filter(|&target| !around.creatures.iter().any(|one| one.id == target));
    if gone.is_some() && gone != mob.think.missing {
        mob.think.wake(Wake::TargetGone);
    }
    mob.think.missing = gone;
}

/// A mob thinks: its choices scored by its brain (`brain::judge`), or the
/// hand-written scores where its category has none, the best started, and its
/// next thought set by its category and what it is about.
fn think(
    mob: &mut Mob,
    due: &mut BTreeSet<(u64, Id)>,
    (around, hives): (&Around, &Hives),
    tick: u64,
) {
    let def = around.behaviours.of(mob.kind);
    let category = (mob.think.category).unwrap_or_else(|| Category::of(mob, def, around.grimoire));
    mob.think.category = Some(category);
    let (thought, judged) = judge(mob, (around, hives), (around.brains, category), tick);
    mob.think.thought = Some(thought);
    let (level, creatures) = (around.level, around.creatures);
    let world = (around.others, around.fires, around.lying);
    let (chosen, scores) = choose(
        mob,
        level,
        creatures,
        world,
        (around.behaviours, around.grimoire, judged.as_ref()),
        tick,
    );
    if !scores.options.is_empty() {
        mob.scores.replace(scores);
    }
    if let Some(doing) = chosen {
        let at_rest = mob.doing == Doing::Idle;
        // Seeing someone ends looking into a noise: its choices take over.
        mob.doing = doing;
        mob.target = doing.target();
        if at_rest {
            due.insert((mob.energy.ready_at(tick, mob.speed), mob.id));
        }
    }
    let tier = Tier::of(&mob.doing, mob.think.glance);
    let far = (around.standing.iter()).all(|&at| cells_apart(at, mob.position) > FAR);
    let roll = mob.id.seed().at(&[i64::from(mob.think.thoughts)]);
    mob.think
        .thought(tick, wait(span(category, tier), far, roll));
}
