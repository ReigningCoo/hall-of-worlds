//! What armour does against blows (weapon damage and armour plan PR 2, owner
//! 2026-11-29): each piece takes a share off each damage type (`Reduction`, from
//! its material, quality and construction), covers a share of each place it is
//! worn on (`Piece::cover`, from its shape), and a blow meets the layers Outer to
//! Skin in turn, each one either missed or met (`guards_at`, `through`). Pure
//! rules: the server's hits use them from PR 4. See
//! `docs/context/shared/protection.md` and `docs/context/combat-armour.md`.

mod cover;
mod cover_limbs;
mod layers;
mod made;
mod natural;
mod reduction;
mod spread;

pub use cover::FULL_COVER;
pub use layers::{Guard, expected_through, guards_at, guards_on, through, through_met};
pub use made::{Piece, pieces};
pub use natural::{coat_reduction, natural_guard};
pub use reduction::{
    MATERIAL_MOST, QUALITY_MOST, Reduction, material_share, profile, quality_share,
};
pub use spread::Spread;

#[cfg(test)]
mod natural_tests;
#[cfg(test)]
mod spread_tests;
#[cfg(test)]
mod tests;
