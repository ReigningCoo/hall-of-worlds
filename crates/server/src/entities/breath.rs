//! Mobs drawing breath (dragons plan PR 2, `shared::breath`): a grown one
//! with a breath, fighting someone near enough with nothing between them,
//! scores drawing it against its blows (`chance`), never with its own kind or
//! friends in the way. Its way is fixed as it begins: it stands still and
//! doesn't turn until it comes out (`Mob::face`), so whoever it is aimed at
//! can step aside. Then `connections::breathe_out` lands it. Players who see
//! it are told as it is drawn (`tell.rs`).

mod tell;

use shared::behaviour::Relation;
use shared::breath::{
    Aim, BreathKind, Cone, RECOVER_TICKS, WAIT_TICKS, WIND_UP_TICKS, breath_of, breather,
};
use shared::dungeon::Level;
use shared::energy::ticks_cost;
use shared::flight::Flight;
use shared::hit_location::Sector;
use shared::id::Id;
use shared::livestock::Stage;
use shared::relief::Relief;
use shared::spot::{CELL_SPAN, Spot as Units};

use super::choice::CastTurn;
use super::{ATTACK_GAP, Doing, Mob, Spot};
use crate::ServerWorld;
use crate::combat::{Act, Pending, luck};
use crate::storage::SiteId;

pub(super) use tell::{being_drawn, tell_breaths};

/// A breath coming out: whose, and as it was aimed.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Breathing {
    pub mob: Id,
    pub kind: BreathKind,
    pub mouth: u8,
    pub aim: Aim,
}

/// How likely a mob that may is to draw breath rather than do anything else
/// this turn, in 100: at one enemy, more for each other it would catch, and
/// more while they are still out of reach of its bite.
const ONE_ENEMY: u64 = 25;
const EACH_MORE: u64 = 20;
const NOT_BESIDE: u64 = 15;
const MOST: u64 = 90;
/// The same, up over them (`swoop.rs`).
const FROM_THE_AIR: u64 = 45;

/// How far short of its reach whoever it aims at must be, in units, so a step
/// back is not all it takes.
const INSIDE: u64 = CELL_SPAN as u64;

/// The chance, in 100, of drawing breath with `caught` enemies in the way, one
/// of them the one it fights, `beside` it or not, itself up `high` or not.
fn chance(caught: usize, beside: bool, high: bool) -> u64 {
    let more = caught.saturating_sub(1) as u64 * EACH_MORE;
    let nearing = if beside { 0 } else { NOT_BESIDE };
    let over = if high { FROM_THE_AIR } else { 0 };
    (ONE_ENEMY + more + nearing + over).min(MOST)
}

impl Mob {
    /// The breath it is drawing, if it is: what, from which mouth, and when
    /// it comes out.
    pub(super) fn breathing(&self) -> Option<(BreathKind, u8, u64)> {
        match self.fight.pending {
            Some(Pending {
                act: Act::Breathe { kind, mouth, .. },
                lands_at,
                ..
            }) => Some((kind, mouth, lands_at)),
            _ => None,
        }
    }

    /// Whoever it would breathe at: the one it fights or keeps off.
    fn breathes_at(&self) -> Option<Id> {
        match self.doing {
            Doing::Going { after, gap, .. } if gap == ATTACK_GAP => Some(after),
            Doing::Guarding { against, .. } => Some(against),
            _ => None,
        }
    }
}

/// `mob`'s turn may be to draw its breath: what it cost, or `None` to carry on.
pub(super) fn breath_turn(
    mob: &mut Mob,
    (level, relief): (&Level, Option<&Relief>),
    spots: &[Spot],
    tick: u64,
    turn: &CastTurn,
) -> Option<u32> {
    let breather = breather(mob.kind)?;
    let mouth = 0;
    let kind = breath_of(mob.kind, mob.id, mouth)?;
    let target = mob.breathes_at()?;
    if tick < mob.fight.breath_ready || mob.stage(turn.minutes) != Stage::Adult {
        return None;
    }
    let me = mob.body(relief);
    let foe = spots.iter().find(|spot| spot.id == target)?;
    let them = foe.body(relief);
    let aim = Aim::at(&me, &them)?;
    let cone = Cone::of(&me, &aim, &breather);
    let apart = cone.mouth.at.distance(them.at);
    if apart + INSIDE > breather.reach || !cone.catches(level, &them) {
        return None;
    }
    let caught: Vec<&Spot> = (spots.iter())
        .filter(|spot| spot.id != mob.id && cone.catches(level, &spot.body(relief)))
        .collect();
    let friend = |spot: &Spot| {
        let kin = spot.member.is_some_and(|member| {
            let relation = turn.behaviours.relation(mob.member(), member);
            matches!(relation, Relation::Kin | Relation::Ally)
        });
        spot.id != target && (kin || mob.sides_with(spot.id))
    };
    if caught.iter().any(|spot| friend(spot)) {
        return None;
    }
    let beside = apart <= CELL_SPAN as u64;
    let high = mob.flight() == Some(Flight::High);
    let roll = luck(tick, target, mob.id).range_u64(0, 100);
    if roll >= chance(caught.len(), beside, high) {
        return None;
    }
    // Whatever a player does to it now is self-defence.
    for character in caught.iter().filter_map(|spot| spot.character) {
        mob.memory.remember_attacking(character);
    }
    mob.heading = aim.heading;
    mob.fight.breath_ready = tick + WAIT_TICKS;
    mob.fight.pending = Some(Pending {
        target,
        act: Act::Breathe { kind, mouth, aim },
        lands_at: tick + WIND_UP_TICKS,
    });
    Some(ticks_cost(WIND_UP_TICKS + RECOVER_TICKS, mob.speed))
}

/// What gets past the shield of the mob `id` on `place` of a breath from
/// `from`, per mille (`Fighter::breath_past_shield`).
pub(crate) fn breath_past_mob(
    world: &ServerWorld,
    place: (SiteId, u32),
    id: Id,
    from: Units,
) -> u64 {
    let tick = world.action_clock.ticks();
    let population = world.populations.0.get(&place);
    let mob = population.and_then(|one| one.mobs.iter().find(|mob| mob.id == id));
    mob.map_or(1000, |mob| {
        let sector = Sector::of(mob.heading, mob.spot, from);
        mob.defender(tick).breath_past_shield(sector)
    })
}

#[cfg(test)]
mod tests;
