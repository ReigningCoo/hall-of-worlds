//! Erasing an inscription: anyone may, with a tool that would do (owner).

use super::{Backing, Found, Medium, Way, way_to_write};
use crate::item::Item;

/// How long erasing takes, in milliseconds. Dirt, wood, cut stone and inlay
/// are the design's; paper, scratches and bare metal are first guesses
/// (Claude).
pub fn erasing_ms(backing: &Backing) -> u32 {
    let seconds = match backing.medium {
        _ if backing.inlay().is_some() => 5 * 60,
        Medium::Dirt => 2,
        Medium::Paper => 5,
        Medium::Wood | Medium::ScratchedStone => 10,
        Medium::CutStone | Medium::Metal(_) => 30,
    };
    seconds * 1000
}

/// Whether erasing it makes a noise: all but dirt does (Claude).
pub fn erasing_is_heard(medium: Medium) -> bool {
    medium != Medium::Dirt
}

/// How it could be erased with these items: as it is written, with a hammer
/// and chisel for scratches and metal too.
pub fn way_to_erase(medium: Medium, items: &[&Item]) -> Option<Found> {
    way_to_write(medium, items).or_else(|| match medium {
        Medium::ScratchedStone | Medium::Metal(_) => Way::HammerAndChisel.found(medium, items),
        _ => None,
    })
}
