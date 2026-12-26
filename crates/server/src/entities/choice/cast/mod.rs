//! Choosing to cast (mob combat abilities plan PR 5): a caster mob
//! (`shared::grimoire::MobMagic`) in a fight thinks twice a second of the
//! spells it knows (`Choice::Cast`), each scored by its style and role:
//! healing itself when low, a hurt friend in sight (more with its band
//! about), harming or weakening its enemy in reach while keeping it at a
//! range as an archer does, warding or blessing its side as a fight begins,
//! and taking an enemy's spell off a friend or itself. Mana is a budget:
//! enough is kept back for an emergency heal it could cast, by those clever
//! enough to (`need::saves_heal`). The best cast scoring at least
//! `CAST_AT_LEAST` is begun (`CastAsk`, started once every level has had its
//! turn); otherwise it fights as any mob. Hand-written first guesses, a
//! baseline for the brains to come.

mod ask;
mod kept;
mod memory;
mod need;
mod options;
mod turn;

pub(in crate::entities) use ask::start_casts;
pub(in crate::entities) use kept::{kept_of, players_hurt};
pub(crate) use memory::CastMemory;
pub(in crate::entities) use options::heal_reserve;
pub(in crate::entities) use turn::{CastTurn, cast_turn};

#[cfg(test)]
mod tests;
