//! Mobs fighting: attacking an enemy in reach, and being hit by a player.

use shared::ability::Ability;
use shared::combat::{Bleed, Body, Fighter, Guard, Natural, Placed, Swing, Wielded, in_reach};
use shared::creature::CreatureKind;
use shared::dungeon::Level;
use shared::id::Id;
use shared::relief::Relief;
use shared::sheet::Attributes;
use shared::vitals::{Points, Vital};

use super::archer::{MobShot, archer_turn, loose_shot};
use super::choice::{CastTurn, cast_turn, drink_turn};
use super::close_in::close_in;
use super::harmed::{Harmer, MobHit, harm_mob};
use super::timid::strikes_at;
use super::{ATTACK_GAP, Doing, Mob, Spot, Taken};
use crate::ServerWorld;
use crate::combat::{Act, Pending, luck, ticks_for};
use crate::storage::SiteId;

/// What a mob did to a player this tick, for the player's client to be told
/// once every level has had its turn; or to another mob (`mob_blows`).
pub(crate) enum MobBlow {
    Started {
        mob: Id,
        target: Id,
        /// Attack, or Ranged Attack for an archer's shot (`archer`).
        ability: Ability,
        lands_in: u32,
        ready_in: u32,
    },
    Landed {
        mob: Id,
        target: Id,
        kind: CreatureKind,
        attributes: Attributes,
        /// Boxed, as it is the most of this blow (`clippy::large_enum_variant`).
        wielded: Box<Wielded>,
        /// What spells on it do to its blow (a Curse).
        guard: Guard,
        swing: Swing,
        /// Where it stood as the blow landed.
        body: Body,
    },
    Fizzled {
        mob: Id,
        target: Id,
    },
    /// An archer's shot left (`archer`): it flies on its own from here.
    Loosed {
        mob: Id,
        target: Id,
    },
}

impl MobBlow {
    /// Who it is aimed at.
    pub(crate) fn target(&self) -> Id {
        match self {
            Self::Started { target, .. }
            | Self::Landed { target, .. }
            | Self::Fizzled { target, .. }
            | Self::Loosed { target, .. } => *target,
        }
    }
}

impl Mob {
    pub(super) fn fighter(&self) -> Fighter<'_> {
        let attributes = self.spells.attributes().unwrap_or(&self.attributes);
        Fighter::mob(
            self.kind,
            attributes,
            self.wielded,
            &self.worn,
            self.spells.guard(),
        )
    }

    /// As a defender at `tick`: its Defence lowered while out of position.
    pub(crate) fn defender(&self, tick: u64) -> Fighter<'_> {
        let mut fighter = self.fighter();
        fighter.guard = self.fight.out_of_position.guard(fighter.guard, tick);
        fighter
    }

    /// How much Health it has at this tick.
    pub(crate) fn health(&self, tick: u64) -> Points {
        let limits = self.limits();
        self.vitals.at(Vital::Health, limits, tick)
    }

    /// When it is next due: when its blow lands, or when it can act again.
    pub(super) fn next_due(&self, tick: u64) -> u64 {
        match self.fight.pending {
            Some(pending) => pending.lands_at.max(tick + 1),
            None => self.energy.ready_at(tick + 1, self.speed),
        }
    }
}

/// A mob's turn in a fight, if it is in one: its blow landing, or a new one
/// begun at an enemy in reach. What it cost; `None` to go about its business.
/// One not yet in reach of an enemy in the next cell closes in on them
/// (`close_in`). An archer keeps its distance and shoots (`archer`), its
/// shots leaving into `shots`; a caster may cast instead (`cast_turn`), and
/// any mob drink a potion (`drink_turn`).
/// `taken` is where everyone stands, by cell.
pub(super) fn mob_turn(
    mob: &mut Mob,
    (level, relief): (&Level, Option<&Relief>),
    spots: &[Spot],
    (tick, taken): (u64, &Taken),
    (blows, shots, cast): (&mut Vec<MobBlow>, &mut Vec<MobShot>, &mut CastTurn),
) -> Option<u32> {
    let bodies = |mob: &Mob, target: Id| {
        let spot = spots.iter().find(|spot| spot.id == target)?;
        let them = Body::on(relief, spot.at, spot.kind.def().size).flying(spot.flight);
        let me = Body::on(relief, mob.spot, mob.size()).flying(mob.flight());
        Some((me, them))
    };
    let reaches = |mob: &Mob, target: Id, swing: &Swing| {
        bodies(mob, target)
            .is_some_and(|(me, them)| in_reach(level, &me, swing.weapon.reach(), &them))
    };
    if let Some(pending) = mob.fight.pending.take() {
        let swing = match pending.act {
            Act::Strike(swing) => swing,
            Act::Shoot => {
                let aim = (spots, pending.target, tick);
                loose_shot(mob, (level, relief), aim, shots, blows);
                return Some(0);
            }
            _ => return Some(0),
        };
        mob.fight.attacks += 1;
        let target = pending.target;
        let landing = bodies(mob, target)
            .filter(|(me, them)| in_reach(level, me, swing.weapon.reach(), them));
        blows.push(if let Some((body, _)) = landing {
            MobBlow::Landed {
                mob: mob.id,
                target,
                kind: mob.kind,
                attributes: *mob.spells.attributes().unwrap_or(&mob.attributes),
                wielded: Box::new(mob.wielded),
                guard: mob.spells.guard(),
                swing,
                body,
            }
        } else {
            MobBlow::Fizzled {
                mob: mob.id,
                target,
            }
        });
        return Some(0);
    }
    if let Some(cost) = drink_turn(mob, spots, tick, cast) {
        return Some(cost);
    }
    if let Some(cost) = cast_turn(mob, (level, relief), spots, (tick, taken), cast) {
        return Some(cost);
    }
    // One after an enemy, closing in to attack, a timid one caught near one, or
    // one breaking out of a corner.
    let timid = strikes_at(mob, spots).map(|spot| spot.id);
    let after = match (timid, mob.doing) {
        (Some(from), _) => from,
        (None, Doing::Going { after, gap, .. }) if gap == ATTACK_GAP => after,
        _ => return None,
    };
    if timid.is_none()
        && let Some(cost) = archer_turn(mob, (level, relief), spots, (tick, taken), after, blows)
    {
        return Some(cost);
    }
    // A breed's sting takes its turn after its bite (`InHive::sting`).
    let sting = (mob.hive.is_some_and(|member| member.sting)).then_some(Natural::Sting);
    let swing = mob.fighter().swing_with(mob.fight.attacks, sting);
    if !reaches(mob, after, &swing) {
        let (me, them) = bodies(mob, after)?;
        return close_in(mob, level, (&me, &them), swing.weapon.reach(), taken);
    }
    // Hurt by them lately: it may raise its guard instead (`choice`).
    if timid.is_none()
        && let Some(cost) = super::choice::defend_turn(mob, after, tick)
    {
        return Some(cost);
    }
    let lands_in = ticks_for(swing.wind_up, mob.speed);
    mob.fight.pending = Some(Pending {
        target: after,
        act: Act::Strike(swing),
        lands_at: tick + lands_in,
    });
    let player = spots.iter().find(|spot| spot.id == after);
    match (timid, mob.doing, player) {
        // Breaking out: a blow fewer, then the dash past them.
        (Some(_), Doing::Breakout { .. }, Some(foe)) => {
            super::breakout::struck(mob, level, foe.position, taken)
        }
        // Once: it steps away before it may strike again.
        (Some(_), _, _) => {
            mob.doing = Doing::Fleeing {
                from: after,
                struck: true,
            }
        }
        _ => {}
    }
    // Whatever a player does to it now is self-defence.
    if let Some(character) = player.and_then(|spot| spot.character) {
        mob.memory.remember_attacking(character);
    }
    blows.push(MobBlow::Started {
        mob: mob.id,
        target: after,
        ability: Ability::Attack,
        lands_in: lands_in as u32,
        ready_in: ticks_for(swing.cost, mob.speed) as u32,
    });
    Some(swing.cost)
}

/// Who struck a mob, and with what.
pub(crate) struct Striker<'a> {
    pub id: Id,
    pub position: (i64, i64),
    pub fighter: Fighter<'a>,
    pub swing: Swing,
    /// A blow, a kick or a shield's bash.
    pub with: StrikeWith,
    /// Where it stands, for where its blow can land (`None` off levels).
    pub body: Option<Body>,
}

/// How a player struck a mob.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum StrikeWith {
    /// A blow with what is held (`Fighter::harm`).
    Swing,
    /// A kick, and whether it shoves the mob a step away (`Fighter::kick_harm`).
    Kick { shoved: bool },
    /// A bash with the shield held (`Fighter::bash_harm`).
    Bash,
}

/// A player's blow lands on a mob on `place` (whose own level is `here_index`):
/// it is harmed as `harm_mob` says. `None` if it is no longer there.
pub(crate) fn hit_mob(
    world: &mut ServerWorld,
    (place, here_index): ((SiteId, u32), u32),
    mob: Id,
    by: Striker,
    tick: u64,
) -> Option<MobHit> {
    let population = world.populations.0.get(&place)?;
    let one = population.mobs.iter().find(|one| one.id == mob)?;
    let placed = by.body.map(|attacker| Placed {
        attacker,
        target: Body::on(population.relief(), one.spot, one.size()).flying(one.flight()),
        heading: one.heading,
    });
    let mut rng = luck(tick, by.id, mob);
    let defender = one.defender(tick);
    let hit = match by.with {
        StrikeWith::Kick { shoved } => {
            (by.fighter).kick_harm(&defender, shoved, placed.as_ref(), &mut rng)
        }
        StrikeWith::Bash => (by.fighter).bash_harm(&defender, placed.as_ref(), &mut rng),
        StrikeWith::Swing => (by.fighter).harm(&by.swing, &defender, placed.as_ref(), &mut rng),
    };
    // A sneak attack (a blow on one caught off guard), a hidden part met
    // for the first time this fight, or a critical by skill.
    let off_guard = one.off_guard();
    let population = world.populations.0.get_mut(&place)?;
    let one = population.mobs.iter_mut().find(|one| one.id == mob)?;
    let critical = (one.fight).critical(by.id, (off_guard, hit.hidden, hit.skilled), tick);
    let harm = shared::combat::critical_harm(hit.harm, critical);
    let harmer = Harmer {
        id: by.id,
        position: by.position,
        kind: by.fighter.kind,
        member: None,
        struck: hit.struck,
        critical: critical.is_some(),
        how: shared::combat::HarmKind::Blow,
    };
    let mob_hit = harm_mob(world, (place, here_index), mob, harm, harmer, tick)?;
    // A critical cut or stab may leave it bleeding (combat feedback plan PR 5).
    let bleed = Bleed::of(harmer.critical, hit.struck, harm, hit.skill, tick);
    super::bleed_mob(world, (place, here_index), mob, bleed, harmer);
    Some(MobHit {
        natural: hit.natural,
        met: shared::durability::touching(mob_hit.kind, hit.met),
        ..mob_hit
    })
}
