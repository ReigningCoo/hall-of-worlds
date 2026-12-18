//! Mobs' magic (mob combat abilities plan PR 3): the grimoire, named spells
//! built from the players' own steps (`shared::spell`) and tagged by what
//! they are for (`Role`), as data (`grimoire/grimoire.ron`, built in, plus a
//! server's mods by key); magic styles, each weighing the roles; and a mob's
//! magic, rolled from its id: whether it casts, its style, the spells it
//! knows and the skills to cast them. Nothing here is saved, and only the
//! server uses it. See `docs/context/shared/grimoire.md`.

mod chance;
mod def;
mod from_book;
mod mob_magic;
mod role;
mod roles_of;
mod style;
mod table;

pub use chance::{CASTER_KINDS, caster_permille};
pub use def::GrimoireSpell;
pub use from_book::book_of;
pub use mob_magic::{LEAST_MAGIC_PERCENT, MOST_MAGIC_PERCENT, MobMagic};
pub use role::Role;
pub use roles_of::{design_roles, roles_of};
pub use style::MagicStyle;
pub use table::Grimoire;

#[cfg(test)]
mod book_tests;
#[cfg(test)]
mod tests;
