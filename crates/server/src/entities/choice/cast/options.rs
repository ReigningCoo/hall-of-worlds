//! The casts a caster mob may make now: for each spell it knows and each of
//! its roles, who it would be cast at (itself, a friend, its enemy) when they
//! are within the spell's reach with a clear line, scored by its style
//! (`need`) and kept within its Mana budget, the best first.

use shared::combat::{Body, distance};
use shared::dungeon::{Level, spots_are_clear};
use shared::grimoire::{MobMagic, Role};
use shared::id::Id;
use shared::spell::{Spell, WhereStep, spell_cost, where_reach};
use shared::vitals::Points;

use super::super::{Choice, Scored};
use super::memory::CastMemory;
use super::need::{
    CAST_AT_LEAST, DISPEL, GUARD, HARM, WEAKEN, affords, heal_friend, heal_self, reserve, score,
};

/// How long after warding or blessing it does so again, in ticks: 30 s.
pub(crate) const GUARD_AGAIN: u64 = 30 * 20;
/// How long after weakening someone it weakens them again, in ticks: 20 s.
pub(crate) const WEAKEN_AGAIN: u64 = 20 * 20;

/// What a caster mob sees as it thinks of casting.
pub(in crate::entities) struct View<'a> {
    pub level: &'a Level,
    pub id: Id,
    pub me: Body,
    pub hurt: i32,
    /// An enemy's spell lies on it.
    pub cursed: bool,
    /// Running away: it only heals itself.
    pub fleeing: bool,
    /// Whom it fights or flees, where they stand.
    pub enemy: Option<(Id, Body)>,
    /// Its kin and allies in sight: who, where, how hurt, cursed.
    pub friends: Vec<(Id, Body, i32, bool)>,
    pub memory: CastMemory,
    pub mana: Points,
    /// The most Mana it can have.
    pub full: Points,
    /// It keeps Mana back for an emergency heal (`need::saves_heal`).
    pub saves: bool,
    pub tick: u64,
}

/// One cast it may make: the choice and its score, its role, the spell (its
/// place among those it knows) and whom it is cast at.
#[derive(Clone, Debug)]
pub(in crate::entities) struct CastOption {
    pub scored: Scored,
    pub role: Role,
    pub spell: u8,
    pub at: Id,
}

/// What each spell `magic` knows costs, in its order.
fn costs_of(magic: &MobMagic) -> Vec<Points> {
    (magic.spells.iter())
        .map(|known| spell_cost(&known.spell, Some(&magic.skills)))
        .collect()
}

fn spells_with<'a>(
    magic: &'a MobMagic,
    costs: &'a [Points],
) -> impl Iterator<Item = (&'a [Role], Points)> {
    (magic.spells.iter().zip(costs)).map(|(known, &cost)| (&known.roles[..], cost))
}

/// The Mana `magic`'s caster needs for an emergency heal (`reserve`); `None`
/// if it has no spell healing itself that it could cast with its Mana `full`.
pub(in crate::entities) fn heal_reserve(magic: &MobMagic, full: Points) -> Option<Points> {
    let costs = costs_of(magic);
    reserve(spells_with(magic, &costs), full)
}

/// Every cast `magic` allows in `view`, scoring at least `CAST_AT_LEAST`
/// and affordable, the best first.
pub(in crate::entities) fn cast_options(magic: &MobMagic, view: &View) -> Vec<CastOption> {
    let costs = costs_of(magic);
    let kept = (view.saves)
        .then(|| reserve(spells_with(magic, &costs), view.full))
        .flatten()
        .unwrap_or(Points::ZERO);
    let mut options = Vec::new();
    for (index, (known, &cost)) in magic.spells.iter().zip(&costs).enumerate() {
        for &role in &known.roles {
            if view.fleeing && role != Role::HealSelf {
                continue;
            }
            let Some((at, need)) = aim(view, &known.spell, role) else {
                continue;
            };
            let score = score(magic.style, role, need);
            if score < CAST_AT_LEAST || !affords(view.mana, cost, kept, role == Role::HealSelf) {
                continue;
            }
            let spell = index as u8;
            options.push(CastOption {
                scored: Scored {
                    choice: Choice::Cast { spell, at },
                    score,
                },
                role,
                spell,
                at,
            });
        }
    }
    options.sort_by_key(|option| -option.scored.score);
    options
}

/// Whom `spell` would be cast at for `role`, and how much it is needed.
fn aim(view: &View, spell: &Spell, role: Role) -> Option<(Id, i32)> {
    let first = spell.first_where();
    // On itself: a step of effects first, or a where aimed at itself.
    let on_me = first.is_none_or(|step| step.filters.caster);
    let reached = |body: &Body| first.is_some_and(|step| in_reach(view, step, body));
    let friend_spell = first.is_some_and(|step| step.filters.friend && !step.filters.caster);
    match role {
        Role::HealSelf => on_me.then(|| (view.id, heal_self(view.hurt))),
        Role::HealFriend => {
            let friends = view.friends.len() as i32;
            let (id, _, hurt, _) = (view.friends.iter())
                .filter(|(_, body, _, _)| reached(body))
                .max_by_key(|(_, _, hurt, _)| *hurt)?;
            let at = if on_me { view.id } else { *id };
            Some((at, heal_friend(*hurt, friends)))
        }
        Role::Harm | Role::Weaken => {
            let (enemy, body) = view.enemy.as_ref()?;
            if on_me || !reached(body) {
                return None;
            }
            let need = match role {
                Role::Harm => HARM,
                _ if view.memory.weakened_since(*enemy, view.tick, WEAKEN_AGAIN) => 0,
                _ => WEAKEN,
            };
            Some((*enemy, need))
        }
        Role::Ward | Role::Bless => {
            if view.enemy.is_none() || view.memory.guarded_since(view.tick, GUARD_AGAIN) {
                return None;
            }
            if !friend_spell {
                return on_me.then_some((view.id, GUARD));
            }
            let (id, _, _, _) = view.friends.iter().find(|(_, body, _, _)| reached(body))?;
            Some((*id, GUARD))
        }
        Role::Dispel if !friend_spell => (on_me && view.cursed).then_some((view.id, DISPEL)),
        Role::Dispel => {
            let (id, _, _, _) =
                (view.friends.iter()).find(|(_, body, _, cursed)| *cursed && reached(body))?;
            Some((*id, DISPEL))
        }
        // Escaping isn't chosen yet: its spells are cast for their other roles.
        Role::Escape => None,
    }
}

/// Whether `step` reaches someone at `body` from the caster, with nothing in
/// the way.
fn in_reach(view: &View, step: &WhereStep, body: &Body) -> bool {
    distance(&view.me, body) <= where_reach(step, &view.me, body)
        && spots_are_clear(view.level, view.me.at, body.at)
}
