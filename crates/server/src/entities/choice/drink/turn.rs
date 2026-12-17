//! A mob's turn to drink: in a fight, every so often, it thinks of the
//! potions it carries (`Choice::Drink`), a Health potion when hurt, a Mana
//! one when a caster is short of its emergency heal's Mana, both wanted more
//! with no enemy next to it. A caster able to heal itself by spell leaves
//! its Health potions alone, so it heals one way at a time; and nothing is
//! drunk while a spell is under way. Drinking is the player's (`brewing::
//! drunk`): Health and Mana at once, attributes as effects lying on it
//! (`MobSpells`), the same cooldowns, the bottle emptied once every level
//! has had its turn (`make_drinks`).

use shared::brewing::{Combination, drunk};
use shared::durability::freshened;
use shared::energy::handling_cost;
use shared::grimoire::MobMagic;
use shared::herb::Stat;
use shared::id::Id;
use shared::potion::POTION_GRAMS;
use shared::vitals::{Points, Vital};

use super::super::super::think::{IN_FIGHT, Intention};
use super::super::super::{ATTACK_GAP, Doing, Mob, Spot, cells_apart};
use super::super::{CastTurn, Choice, Scored, heal_reserve, hurt};
use super::need::{DRINK_AT_LEAST, for_health, for_mana};

/// How often a mob thinks of drinking, in ticks: twice a second.
const THINK_EVERY: u64 = IN_FIGHT;

/// `mob`'s turn to drink among `spots`: what it cost, or `None` to fight on.
pub(in crate::entities) fn drink_turn(
    mob: &mut Mob,
    spots: &[Spot],
    tick: u64,
    cast: &CastTurn,
) -> Option<u32> {
    // A hireling told not to drink (PR 12).
    if !mob.drinks_potions() {
        return None;
    }
    let memory = &mut mob.fight.drink;
    if memory.potions.is_empty() || cast.casting.contains(&mob.id) || tick < memory.next_think {
        return None;
    }
    memory.next_think = tick + THINK_EVERY;
    let enemy = enemy_of(&mob.doing)?;
    let pressed = (spots.iter().find(|spot| spot.id == enemy))
        .is_some_and(|spot| cells_apart(mob.position, spot.at.cell()) <= 1);
    let wanted = wants(mob, cast, pressed, tick);
    mob.scores
        .set_drinks(wanted.iter().map(|&(_, scored)| scored));
    let (index, _) = (wanted.into_iter())
        .filter(|(_, scored)| scored.score >= DRINK_AT_LEAST)
        .max_by_key(|(_, scored)| scored.score)?;
    Some(drink(mob, index, tick))
}

/// Whom it fights or flees, if it is in a fight.
pub(in crate::entities) fn enemy_of(doing: &Doing) -> Option<Id> {
    match *doing {
        Doing::Going { after, gap, .. } | Doing::Following { after, gap, .. }
            if gap == ATTACK_GAP =>
        {
            Some(after)
        }
        Doing::Guarding { against, .. } => Some(against),
        Doing::Fleeing { from, .. } | Doing::Breakout { from, .. } => Some(from),
        _ => None,
    }
}

/// The potions it would drink now, each by its place among those it carries
/// and scored: the best for Health, and for Mana.
fn wants(mob: &Mob, cast: &CastTurn, pressed: bool, tick: u64) -> Vec<(usize, Scored)> {
    let mana = mob.vitals.at(Vital::Mana, mob.limits(), tick);
    let (reserve, heals) = MobMagic::of_member(mob.member(), mob.id, cast.grimoire)
        .map_or((Points::ZERO, false), |magic| heal_reserve(&magic));
    let by_spell = heals && mana >= reserve;
    let health = (!by_spell).then(|| (Stat::Health, for_health(hurt(mob, tick), pressed)));
    let short = for_mana(heals && mana < reserve, pressed);
    let needs = health.into_iter().chain([(Stat::Mana, short)]);
    (needs.filter(|&(_, need)| need > 0))
        .filter_map(|(stat, need)| {
            let index = pick(mob, stat, tick)?;
            let choice = Choice::Drink(mob.fight.drink.potions[index].stack);
            Some((
                index,
                Scored {
                    choice,
                    score: need,
                },
            ))
        })
        .collect()
}

/// Which potion it drinks for `stat`: the strongest whose cooldown is over.
pub(super) fn pick(mob: &Mob, stat: Stat, tick: u64) -> Option<usize> {
    let memory = &mob.fight.drink;
    (memory.potions.iter().enumerate())
        .filter(|(_, potion)| (memory.cooldowns).ready(Combination::of(&potion.contents), tick))
        .filter_map(|(index, potion)| Some((index, potion.helps(stat)?)))
        .max_by_key(|&(_, steps)| steps)
        .map(|(index, _)| index)
}

/// Drinks a bottle of the potion at `index` among those it carries at
/// `tick`: what handling it cost.
fn drink(mob: &mut Mob, index: usize, tick: u64) -> u32 {
    mob.acts(Intention::Drink);
    let potion = mob.fight.drink.potions.remove(index);
    let done = drunk(&potion.contents, potion.quality, tick);
    for effect in freshened(done.effects, potion.condition) {
        mob.spells.lay(effect);
    }
    let limits = mob.limits();
    for (vital, amount) in done.vitals {
        if amount > 0 {
            (mob.vitals).restore(vital, Points(amount.unsigned_abs()), limits, tick);
        }
    }
    mob.refresh_spells(tick);
    let memory = &mut mob.fight.drink;
    (memory.cooldowns).drank(Combination::of(&potion.contents), tick);
    memory.drunk.push(potion.stack);
    handling_cost(POTION_GRAMS)
}
