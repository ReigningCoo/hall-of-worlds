//! Lasting effects landing on creatures (magic plan PR 12): Earth's
//! paralysis and a Curse take hold only by the ratio contest (paralysis
//! against Will, a Curse against Aura, each with Warding), a poison's harm a
//! second is shared out by resisting as harm is, and Stoneskin, an Illusion
//! and Warding, which help, always lie on whoever they land on. Players keep
//! them on their sheet (`Sheet::add_effect`), paralysis spending the energy
//! it lasts as a drunken collapse does; mobs as `entities::lay_on_mob`.
//! PR 13: Slow and Weakness take hold as a Curse does, Calm and Fear as
//! paralysis does (on mobs only, so far); Haste, Blessing, Light, Darkness,
//! Levitate, a Teleport and being held from one always lie on whoever they
//! land on, a Teleport never on someone held. Poisoning someone else is
//! harming them, so it counts as fighting for a player caster.

use shared::bonus::Effect as Timed;
use shared::breath::sheltered;
use shared::spell::{
    ANCHORED, CALMED, CURSED, FRIGHTENED, PARALYSED, POISONED, Part, SLOWED, TELEPORTING, WEAKENED,
    effect_power, lasting, poison, poison_per_second, resisted, takes_hold,
};

use super::super::Client;
use super::caster::Caster;
use super::effects::Landing;
use super::harm::share;
use crate::ServerWorld;
use crate::combat::luck;
use crate::entities::lay_on_mob;

/// `count` of `part` lie on each target they take hold on. Whether any did.
pub(super) fn lay_lasting(
    clients: &mut [Client],
    caster: &Caster,
    world: &mut ServerWorld,
    at: &Landing,
    targets: &[usize],
    (part, count): (Part, u32),
) -> bool {
    let skills = caster.skills();
    let power = effect_power(part.effect, &caster.attributes, skills);
    let percent = at.breath.as_ref().map_or(100, |breath| breath.percent);
    let per_second = share(poison_per_second(skills), percent);
    let made = lasting(part, count, skills, at.tick);
    let by = caster.harmer();
    let (mut changed, mut fought) = (false, false);
    for &index in targets {
        let id = at.present.ids[index];
        let mut rng = luck(at.tick, by.id, id);
        let player = at.present.players[index];
        let against_will = matches!(part, PARALYSED | CALMED | FRIGHTENED);
        let against_aura = matches!(part, CURSED | SLOWED | WEAKENED);
        if against_will && !takes_hold(power, at.present.wills[index], &mut rng)
            || against_aura && !takes_hold(power, at.present.resistances[index], &mut rng)
        {
            continue;
        }
        let effect = match part {
            // Players have no feelings for a spell to change, yet.
            CALMED | FRIGHTENED if player.is_some() => continue,
            POISONED => {
                let resistance = at.present.resistances[index];
                let harm = resisted(per_second, power, resistance);
                // Behind a shield, less of a breath.
                let harm = sheltered(per_second, harm, at.past_shield(index));
                poison(harm, count, at.tick)
            }
            _ => match &made {
                Some(effect) => effect.clone(),
                None => return changed,
            },
        };
        let laid = match player {
            Some(player) => lay_on_player(&mut clients[player], effect, at.tick),
            None => {
                (at.place).is_some_and(|place| lay_on_mob(world, place, id, effect, by, at.tick))
            }
        };
        changed |= laid;
        fought |= laid && part == POISONED && index != 0;
    }
    if fought {
        caster.in_combat(clients, at.tick);
    }
    changed
}

/// A spell's `effect` lies on a player from `tick` (a Teleport never on one
/// held from teleporting).
fn lay_on_player(client: &mut Client, effect: Timed, tick: u64) -> bool {
    use shared::bonus::Source;
    if effect.source == Source::Spell(TELEPORTING) && client.sheet.has_spell(ANCHORED) {
        return false;
    }
    client.lay_effect(effect, tick);
    client.send_sheet(tick);
    client.send_vitals(tick);
    true
}
