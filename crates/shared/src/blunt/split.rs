//! `Shares`: how a blunt weapon's harm divides between cut, stab and blunt,
//! from its head's parts (the research's proposed splits). Rigid heads never
//! pass 10% cut (owner's line, 2026-12-01); a lash may. A hidden part counts
//! nothing here: only aim brings it out (blunt weapons plan PR 9). Combat
//! takes these up in PR 2.

use super::{Back, BluntForm, Face, Head, Material, Top};

/// Shares of harm in thousandths, adding up to 1000.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Shares {
    pub cut: u16,
    pub stab: u16,
    pub blunt: u16,
}

/// The most of a rigid head's harm that may cut, in thousandths.
pub const MOST_RIGID_CUT: u16 = 100;
/// The most that may stab, so something always strikes blunt.
const MOST_STAB: u16 = 900;

const fn shares(cut: u16, stab: u16) -> Shares {
    Shares {
        cut,
        stab,
        blunt: 1000 - cut - stab,
    }
}

impl BluntForm {
    /// How its harm divides, before anything a hidden part adds.
    pub fn shares(&self) -> Shares {
        let base = match self.head_kind {
            Head::Lash if self.tails > 1 || self.spikes => shares(600, 0),
            Head::Lash if self.head_material == Material::Rawhide => shares(300, 0),
            Head::Lash => shares(400, 0),
            Head::Plain | Head::SideHandle | Head::Hook | Head::Spade | Head::Fan => shares(0, 100),
            Head::Prongs => shares(0, 300),
            Head::Flanged => shares(0, 50),
            Head::Studded => shares(0, 100),
            Head::SpikedBall => shares(0, 300),
            Head::Face if self.face == Face::Split => shares(0, 100),
            Head::Pick => shares(0, 600),
            Head::Dart => shares(0, 800),
            Head::Rods => shares(0, 200),
            _ => shares(0, 0),
        };
        if base.cut > 0 {
            return base;
        }
        let spikes = match (self.spikes, self.head_kind) {
            (false, _) => 0,
            (true, Head::Weight) => 250,
            (true, _) => 200,
        };
        let top = match self.top {
            Top::None => 0,
            Top::ShortSpike => 100,
            Top::LongSpike => 200,
        };
        let back = match self.back {
            Back::Beak | Back::Spike | Back::Pick => 400,
            _ => 0,
        };
        // A pick's own point already stabs: what is behind it adds less.
        let back = if self.head_kind == Head::Pick {
            back / 4
        } else {
            back
        };
        shares(0, (base.stab + spikes + top + back).min(MOST_STAB))
    }
}
