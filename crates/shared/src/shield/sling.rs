//! Shields slung on the back (shields plan PR 6, owner 2026-12-01): only
//! Round, Kite and Tower shields go there, over whatever is on the back (a
//! pack stays worn and reachable). From behind one defends by its leaf at
//! half and stops missiles by its face (`combat`'s `block.rs`,
//! `shot_block.rs`). It costs, by how much of an ordinary body it covers:
//! moves slower and less Agility (its worn bonuses, `bonus::item_bonuses`),
//! and less Defence power from the front and sides (`combat::Fighter::block`).

use super::{Family, MOST_COVER, ShieldForm, cover_of};
use crate::body::Frame;
use crate::creature::{CreatureKind, Size};

/// How much more moves cost with the largest shield slung, in percent (a
/// first guess).
pub const SLUNG_MOVE_PERCENT: u32 = 20;

/// How much less Agility the largest shield slung leaves, in percent (a
/// first guess).
pub const SLUNG_AGILITY_PERCENT: u32 = 15;

/// How much less Defence power from the front and sides the largest shield
/// slung leaves, per mille (a first guess): it hangs in the way.
pub const SLUNG_FRONT_LOSS: u64 = 200;

/// What a slung shield keeps of its leaf's Defence from behind, per mille
/// (owner: half).
pub const SLUNG_SHARE: u64 = 500;

impl Family {
    /// Whether a shield of this family can be slung on the back: not a
    /// buckler (owner, 2026-12-01).
    pub fn slings(self) -> bool {
        self != Family::Buckler
    }
}

impl ShieldForm {
    /// Whether it can be slung on the back (`Family::slings`).
    pub fn slings(&self) -> bool {
        self.family().slings()
    }
}

/// How much of an ordinary body a face of `face_cm2` covers, per mille, at
/// its own scale (forms are sized for an ordinary person, `ShieldForm`), so
/// the same shield costs the same to anyone it fits.
pub fn slung_cover(face_cm2: u32) -> u32 {
    Frame::of(CreatureKind::Human).map_or(0, |frame| {
        cover_of(face_cm2, Size::Medium, (&frame, Size::Medium))
    })
}

/// `most` scaled by how much a face of `face_cm2` covers, from nothing to
/// all of it at `MOST_COVER`.
pub fn by_cover(face_cm2: u32, most: u64) -> u64 {
    u64::from(slung_cover(face_cm2)) * most / u64::from(MOST_COVER)
}
