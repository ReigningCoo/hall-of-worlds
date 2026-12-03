//! Sheaths, scabbards and frogs (leatherwork plan PR 1, owner's decision
//! 2026-12-01): weapons' holders hung from the belt, keeping a weapon to hand
//! with the hands free. A sheath takes a knife or dagger, a scabbard a sword,
//! a frog (or a metal hanger) a one-handed axe, mace or hammer: one weapon
//! each, fitting by its blade's length (a frog by its haft's). Tied to a belt
//! beside its bag slots, up to `HUNG_MOST` at a time (Claude's default, for
//! the owner to change): `item::Inventory`'s `tying.rs`. Leather, a wooden
//! core covered in leather, or fitted with metal. Shops sell them first;
//! Leatherwork makes them later. Drawing a weapon from one, and putting it
//! back, is quick (`draw.rs`, `energy::drawing_cost`, the Draw Weapon ability).

mod draw;
mod fit;
mod form;
mod hanger;
mod roll;
mod sheathed;

pub use draw::{DrawRefused, Drawn};
pub use fit::{fits, takes};
pub use form::SheathForm;
pub use hanger::Hanger;
pub use roll::{materials, roll_sheath, sheath_choices, sheath_for};

/// How many weapons' holders a belt takes besides its bag slots: a sword and
/// a dagger.
pub const HUNG_MOST: usize = 2;

#[cfg(test)]
mod draw_tests;
#[cfg(test)]
mod tests;
