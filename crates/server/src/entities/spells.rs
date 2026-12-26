//! Spells lying on mobs (magic plan PR 12), kept as players keep them
//! (`bonus::Effect`, `Source::Spell`) but not saved: a mob unloaded is free
//! of them. What they do to blows (`combat::Guard`) and to resisting magic
//! is worked out again whenever they change; a spell's poison harms it once
//! a second, as from whoever cast it, so a poisoned mob can die of it.
//! Paralysis holds it still (`hold.rs`).
//! PR 13: Haste and Slow change its pace (`chill.rs`), Blessing and Weakness
//! its attributes in a fight, a Calm keeps it from being unfriendly to anyone
//! (`feeling.rs`) or keeping anyone apart (`timid.rs`) until harmed, and Fear sends it fleeing whoever cast it. A coated
//! weapon's poison (ranged weapons plan PR 8, `coating::wound`) drains and
//! weakens it the same way, as from whoever struck it. A potion it drank
//! (mob combat abilities plan PR 6) lies on it the same way, its attributes
//! counting in fights.

mod ended;

pub(crate) use ended::{dispel_mob_spells, end_mob_spells};

use shared::bonus::{Effect, Source, Stat, Totals};
use shared::coating::Wound;
use shared::combat::Guard;
use shared::energy::{ACTION_TICKS_PER_SECOND, HoldOwed};
use shared::id::Id;
use shared::sheet::Attributes;
use shared::spell::{
    ANCHORED, BLESSED, CALMED, DARKENED, FRIGHTENED, LEVITATING, LIT, PARALYSED, POISONED,
    TELEPORTING, WEAKENED,
};
use shared::vitals::{Points, Vital};

use super::desire::ground_index;
use super::harmed::{Harmer, harm_mob};
use super::hold::hold_mob;
use super::think::Wake;
use super::{Doing, Mob};
use crate::ServerWorld;
use crate::storage::SiteId;

const SECOND: u64 = ACTION_TICKS_PER_SECOND as u64;

/// What spells lie on a mob.
#[derive(Clone, Debug)]
pub(crate) struct MobSpells {
    effects: Vec<Effect>,
    guard: Guard,
    /// Resistance to harmful magic per mille (Warding).
    resisting: u64,
    /// Who poisoned it, for the harm to count as theirs; and when the poison
    /// next harms.
    poisoner: Option<Harmer>,
    next_poison: u64,
    /// Its pace per mille (Haste, Slow).
    pace: u64,
    /// Its attributes with a Blessing's or Weakness's, if one lies on it.
    attributes: Option<Attributes>,
    /// A bleeding wound and who gave it (`bleed.rs`, combat feedback plan
    /// PR 5).
    pub(super) bleed: Option<(shared::combat::Bleed, Harmer)>,
    /// What of the energy it owes is for a paralysis (`ended.rs`).
    pub(super) held: HoldOwed,
}

impl Default for MobSpells {
    fn default() -> Self {
        Self {
            effects: Vec::new(),
            guard: Guard::NONE,
            resisting: 1000,
            poisoner: None,
            next_poison: 0,
            pace: 1000,
            attributes: None,
            bleed: None,
            held: HoldOwed::default(),
        }
    }
}

impl MobSpells {
    /// What they do to blows.
    pub(crate) fn guard(&self) -> Guard {
        self.guard
    }

    /// Resistance to harmful magic per mille.
    pub(crate) fn resisting(&self) -> u64 {
        self.resisting
    }

    /// Its pace per mille (Haste, Slow): 1000 with neither.
    pub(crate) fn pace(&self) -> u64 {
        self.pace
    }

    /// Its attributes with a Blessing's or Weakness's, if one lies on it.
    pub(crate) fn attributes(&self) -> Option<&Attributes> {
        self.attributes.as_ref()
    }

    /// Lays `effect` on it in place of one from the same source (entangling,
    /// `entangle.rs`), or one it replaces (food: `Source::replaced_by`).
    pub(super) fn lay(&mut self, effect: Effect) {
        (self.effects).retain(|old| !old.source.replaced_by(effect.source));
        self.effects.push(effect);
    }

    /// Takes away the effect from `source`: whether there was one.
    pub(super) fn take_off(&mut self, source: Source) -> bool {
        let before = self.effects.len();
        self.effects.retain(|old| old.source != source);
        self.effects.len() != before
    }

    /// Every effect lying on it, for what reads them (Defend's recharge).
    pub(super) fn effects(&self) -> &[Effect] {
        &self.effects
    }

    /// Whether an effect from `source` lies on it.
    pub(super) fn is_under(&self, source: Source) -> bool {
        self.effects.iter().any(|e| e.source == source)
    }

    /// Whether a spell's `part` lies on it.
    pub(crate) fn has(&self, part: shared::spell::Part) -> bool {
        (self.effects.iter()).any(|e| e.source == Source::Spell(part))
    }

    fn refresh(&mut self, tick: u64, base: &Attributes) {
        self.effects.retain(|effect| effect.lasts(tick));
        let totals = Totals::of(self.effects.iter().flat_map(|e| &e.bonuses));
        self.guard = Guard::of(&totals);
        self.resisting = totals.per_mille(Stat::Resistance);
        self.pace = totals.per_mille(Stat::Speed);
        // Attributes moved by a Blessing, a Weakness, a wound or a potion.
        let weakened = self.is_under(Source::Coated(Wound::Weakening));
        let drunk = (self.effects.iter())
            .any(|e| matches!(e.source, Source::Potion(_)) || super::companion::feeds(e.source));
        let blessed = self.has(BLESSED) || self.has(WEAKENED) || weakened || drunk;
        self.attributes = blessed.then(|| totals.attributes(base));
        if !self.effects.iter().any(|e| drains(e.source)) {
            self.poisoner = None;
        }
    }

    /// The poison's harm a second, if it is due at `tick`, and who did it.
    fn poison_due(&mut self, tick: u64) -> Option<(Points, Harmer)> {
        let by = self.poisoner?;
        if tick < self.next_poison {
            return None;
        }
        self.next_poison = tick + SECOND;
        let totals = Totals::of(self.effects.iter().flat_map(|e| &e.bonuses));
        let harm = Points(totals.draining(Vital::Health));
        Some((harm, by))
    }
}

/// Whether an effect from `source` drains Health as its harmer's: a spell's
/// poison, a coated weapon's (`coating::wound`).
fn drains(source: Source) -> bool {
    matches!(
        source,
        Source::Spell(POISONED) | Source::Coated(Wound::Draining)
    )
}

/// What lying on a mob does nothing to: light, floating and teleporting are
/// for players alone so far.
const PLAYERS_ONLY: [shared::spell::Part; 5] = [LIT, DARKENED, LEVITATING, TELEPORTING, ANCHORED];

/// A spell's `effect`, cast by `by`, lies on mob `mob` on `place` from `tick`,
/// in place of one from the same source; a poison counts as theirs, harming
/// from a second on. Paralysis holds it still (`hold.rs`); a Calm stops it
/// fighting and fleeing (sending one that has left its own level back to it),
/// Fear sends it fleeing them. Whether it took (there, and something that
/// changes a mob).
pub(crate) fn lay_on_mob(
    world: &mut ServerWorld,
    place: (SiteId, u32),
    mob: Id,
    effect: Effect,
    by: Harmer,
    tick: u64,
) -> bool {
    if let Source::Spell(part) = effect.source
        && PLAYERS_ONLY.contains(&part)
    {
        return false;
    }
    let paralysis = effect.source == Source::Spell(PARALYSED);
    let ticks = effect.end.unwrap_or(tick).saturating_sub(tick);
    if paralysis {
        hold_mob(world, place, mob, ticks, tick);
    }
    let Some(one) = find(world, place, mob) else {
        return false;
    };
    if paralysis {
        // Spent already, by `hold_mob`.
        one.spells.held.hold(tick, one.speed, ticks);
    }
    if drains(effect.source) {
        one.spells.poisoner = Some(by);
        one.spells.next_poison = tick + SECOND;
    }
    // A Calm stops it fighting and fleeing at once.
    let busy = matches!(one.doing, Doing::Fleeing { .. } | Doing::Breakout { .. });
    if effect.source == Source::Spell(CALMED) && (busy || one.doing.target().is_some()) {
        // One that followed someone off its level goes back to it.
        one.doing = match one.way_back.is_empty() {
            true => Doing::Idle,
            false => Doing::GoingHome { since: tick },
        };
    }
    let due = match effect.source {
        Source::Spell(FRIGHTENED) => Some(one.frighten(by.id, tick)),
        Source::Spell(CALMED) if one.doing != Doing::Idle => Some(one.next_due(tick)),
        _ => None,
    };
    let spells = &mut one.spells;
    // Cast again, it lasts longer (`bonus::Effect::stacked_on`).
    let effect = match spells
        .effects
        .iter()
        .find(|old| old.source == effect.source)
    {
        Some(old) => effect.stacked_on(old),
        None => effect,
    };
    spells.effects.retain(|old| old.source != effect.source);
    spells.effects.push(effect);
    one.refresh_spells(tick);
    // One at rest has no turn to come until it is given one.
    if let (Some(due), Some(population)) = (due, world.populations.0.get_mut(&place))
        && !population.due.iter().any(|&(_, id)| id == mob)
    {
        population.due.insert((due, mob));
    }
    true
}

impl Mob {
    /// Sends it fleeing `from`, waking it: the tick its first step is due.
    fn frighten(&mut self, from: Id, tick: u64) -> u64 {
        self.doing = Doing::Fleeing {
            from,
            struck: false,
        };
        self.wake(Wake::Alarm);
        self.next_due(tick)
    }

    /// Works out what its spells do again at `tick`, its pace too.
    pub(super) fn refresh_spells(&mut self, tick: u64) {
        // What eating restores ends with its effects (`companion::fed_restore`).
        self.vitals.settle(self.limits(), tick);
        self.spells.refresh(tick, &self.attributes);
        self.repace(tick);
    }
}

/// Every tick: forgets mobs' spells that have ended, and harms those a
/// spell's poison is due to harm.
pub(crate) fn poison_mobs(world: &mut ServerWorld, tick: u64) {
    let mut due = Vec::new();
    for (&place, population) in &mut world.populations.0 {
        for mob in &mut population.mobs {
            if mob.spells.effects.is_empty() {
                continue;
            }
            mob.refresh_spells(tick);
            if let Some((harm, by)) = mob.spells.poison_due(tick) {
                due.push((place, mob.id, harm, by));
            }
        }
    }
    for (place, mob, harm, by) in due {
        // On the level it is on now: it may have taken stairs since.
        let on = (place, ground_index(place));
        harm_mob(world, on, mob, harm, by.poisoning(), tick);
    }
}

pub(super) fn find(world: &mut ServerWorld, place: (SiteId, u32), mob: Id) -> Option<&mut Mob> {
    let population = world.populations.0.get_mut(&place)?;
    population.mobs.iter_mut().find(|one| one.id == mob)
}
