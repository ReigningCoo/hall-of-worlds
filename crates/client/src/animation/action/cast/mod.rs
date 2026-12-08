//! Casting gestures (animation plan PR 5): a spell acted out step by step as
//! the server resolves it, for the player and everyone seen, each effect a
//! flourish gathering the power (`gather`) and each where how it is sent
//! (`release`), merged wheres chaining. Arms, wrists and the trunk only.

mod casting;
mod gather;
mod key;
mod moves;
mod release;
mod spell_cast;
mod take;
mod timing;

pub(in crate::animation) use casting::casting;
pub(in crate::animation) use spell_cast::SpellCast;
pub(in crate::animation) use take::take_casts;

#[cfg(test)]
mod tests;
