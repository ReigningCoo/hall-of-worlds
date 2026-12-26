//! How much a caster mob needs a spell of each role now, and its score by
//! its style: plain numbers, so tests can check them without a level. Hand
//! written first guesses, a baseline for the brains to come (mob combat
//! abilities plan PRs 8 to 11).

use shared::grimoire::{MagicStyle, Role};
use shared::id::Id;
use shared::vitals::Points;

/// It heals itself once it has lost this share of its Health, 0 to 100.
pub(crate) const HEAL_SELF_AT: i32 = 50;
/// And a friend once they have lost this share.
pub(crate) const HEAL_FRIEND_AT: i32 = 40;
/// Harming an enemy in reach.
pub(crate) const HARM: i32 = 60;
/// Warding or blessing as a fight begins.
pub(crate) const GUARD: i32 = 70;
/// Taking an enemy's spell off a friend, or itself.
pub(crate) const DISPEL: i32 = 75;
/// Weakening an enemy not weakened lately.
pub(crate) const WEAKEN: i32 = 55;
/// Each friend about adds this much to healing one, for at most 3.
const PER_FRIEND: i32 = 5;
/// A cast scoring less than this is left for fighting as any mob does.
pub(crate) const CAST_AT_LEAST: i32 = 40;
/// With this much Intellect or less a mob never saves Mana for its heal, and
/// with `ALWAYS_SAVES` or more it always does.
pub(crate) const NEVER_SAVES: u16 = 70;
pub(crate) const ALWAYS_SAVES: u16 = 130;

/// Healing itself, having lost `hurt` (0 to 100) of its Health: more the
/// worse it is, nothing above `HEAL_SELF_AT`.
pub(crate) fn heal_self(hurt: i32) -> i32 {
    match hurt >= HEAL_SELF_AT {
        true => 40 + hurt,
        false => 0,
    }
}

/// Healing a friend who has lost `hurt` of their Health, with `friends`
/// of its band and allies about.
pub(crate) fn heal_friend(hurt: i32, friends: i32) -> i32 {
    match hurt >= HEAL_FRIEND_AT {
        true => 30 + hurt * 4 / 5 + PER_FRIEND * friends.clamp(0, 3),
        false => 0,
    }
}

/// A spell of `role` needed this much (0 to about 140), scored by `style`:
/// 0 when the style never casts it.
pub(crate) fn score(style: MagicStyle, role: Role, need: i32) -> i32 {
    let weight = style.weight(role) as i32;
    match weight == 0 || need <= 0 {
        true => 0,
        false => need * (4 + weight) / 10,
    }
}

/// The Mana an emergency heal takes: what the cheapest spell healing itself
/// costs, of those it could cast with its Mana `full`; `None` without one.
pub(crate) fn reserve<'a>(
    known: impl IntoIterator<Item = (&'a [Role], Points)>,
    full: Points,
) -> Option<Points> {
    known
        .into_iter()
        .filter(|(roles, cost)| roles.contains(&Role::HealSelf) && *cost <= full)
        .map(|(_, cost)| cost)
        .min()
}

/// Whether the mob `id` saves Mana for its heal, to live longer, or spends it
/// all on its enemy (owner): the cleverer the likelier, evenly from
/// `NEVER_SAVES` to `ALWAYS_SAVES`. Rolled from its id, so it stays the same
/// sort unless its `intellect` changes.
pub(crate) fn saves_heal(id: Id, intellect: u16) -> bool {
    let roll = id.seed().derive("saves its heal").value() % u64::from(ALWAYS_SAVES - NEVER_SAVES);
    roll < u64::from(intellect.saturating_sub(NEVER_SAVES))
}

/// Whether, with `mana`, it casts a spell costing `cost`: keeping `reserve`
/// back unless the spell is the emergency heal itself.
pub(crate) fn affords(mana: Points, cost: Points, reserve: Points, emergency: bool) -> bool {
    match emergency {
        true => mana >= cost,
        false => mana >= cost.plus(reserve),
    }
}
