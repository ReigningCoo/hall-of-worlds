//! What a designed spell is for, read from its design (companions' home plan
//! PR 5): a hireling's spellbook may hold spells no grimoire entry names (a
//! player's design learnt from a scroll, PR 6 onwards), so its roles come
//! from what the spell does. A design the grimoire holds keeps the
//! grimoire's own roles (`roles_of`).

use super::{Grimoire, Role};
use crate::spell::{Aim, Effect, Mixture, Outcome, Part, Spell, outcomes};

/// The roles of `spell`: those of the grimoire entry with the same design,
/// else those read from the design (`design_roles`).
pub fn roles_of(spell: &Spell, grimoire: &Grimoire) -> Vec<Role> {
    match grimoire.iter().find(|known| known.spell == *spell) {
        Some(known) => known.roles.clone(),
        None => design_roles(spell),
    }
}

/// The roles read from a design, in `Role::ALL`'s order, none repeated: Heal
/// heals the caster when it has no where or Self is set, a friend when it
/// has a where that isn't Self alone; harmful outcomes Harm, or Weaken for
/// curses, poison, fear and slowing; Warding, Illusion and stoneskin Ward;
/// Blessing, Haste, Levitate and Mana Bless; a lone Void, lifting curses and
/// curing poison Dispel; Teleport Escape.
pub fn design_roles(spell: &Spell) -> Vec<Role> {
    let first = spell.first_where();
    let on_self = first.is_none_or(|step| step.filters.caster);
    let on_friend = first.is_some_and(|step| !step.filters.caster || step.filters.friend);
    let mut roles = Vec::new();
    for step in spell.effect_steps() {
        for (outcome, _) in outcomes(step) {
            for role in outcome_roles(outcome, on_self, on_friend) {
                if !roles.contains(&role) {
                    roles.push(role);
                }
            }
        }
    }
    roles.sort();
    roles
}

fn outcome_roles(outcome: Outcome, on_self: bool, on_friend: bool) -> Vec<Role> {
    let part = match outcome {
        Outcome::Mixture(Mixture::Steam) => return vec![Role::Harm],
        Outcome::Mixture(Mixture::Fog) => return Vec::new(),
        Outcome::Part(part) => part,
    };
    match (part.effect, part.reversed) {
        (Effect::Heal, false) => {
            let mut roles = Vec::new();
            if on_self {
                roles.push(Role::HealSelf);
            }
            if on_friend {
                roles.push(Role::HealFriend);
            }
            roles
        }
        (Effect::Void, _) | (Effect::Curse | Effect::Poison, true) => vec![Role::Dispel],
        (Effect::Teleport, false) => vec![Role::Escape],
        (Effect::Warding | Effect::Illusion, false) | (Effect::Earth, true) => vec![Role::Ward],
        (Effect::Blessing | Effect::Haste | Effect::Levitate | Effect::Mana, false) => {
            vec![Role::Bless]
        }
        _ => harmful(part),
    }
}

/// A harmful part's role: Weaken for what lowers rather than hurts.
fn harmful(part: Part) -> Vec<Role> {
    if Outcome::Part(part).aim() != Aim::Harmful {
        return Vec::new();
    }
    let weakens = matches!(
        (part.effect, part.reversed),
        (Effect::Curse | Effect::Poison | Effect::Calm, false)
            | (Effect::Haste | Effect::Blessing | Effect::Calm, true)
            | (Effect::Levitate | Effect::Mana | Effect::Teleport, true)
    );
    vec![if weakens { Role::Weaken } else { Role::Harm }]
}
