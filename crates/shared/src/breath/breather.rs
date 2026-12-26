//! Which creatures breathe, what, and when: a kind's numbers (`Breather`),
//! the breath one creature was made with (`breath_of`), and the times.

use crate::creature::CreatureKind;
use crate::facing::TURN;
use crate::id::Id;
use crate::sheet::Attributes;
use crate::spot::CELL_SPAN;

use super::BreathKind;

/// How long a breath is wound up, in action ticks: 1.5 seconds, however quick
/// the creature is, time enough to see it and walk out of the way.
pub const WIND_UP_TICKS: u64 = 30;
/// How long a creature takes after breathing before it does anything else.
pub const RECOVER_TICKS: u64 = 16;
/// The least time from one breath to the next's beginning: 12 seconds.
pub const WAIT_TICKS: u64 = 12 * 20;

/// How a kind breathes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Breather {
    /// How many of the kind have a breath, per mille.
    pub share: u64,
    /// How many mouths breathe, each with a breath of its own.
    pub mouths: u8,
    /// How far it reaches from the mouth, in units.
    pub reach: u64,
    /// Half the cone's width, as a heading.
    pub half: u16,
    /// How well it does what its effects do, as a skill in percent.
    pub skill: u32,
}

/// How `kind` breathes; `None` for one that never does.
pub const fn breather(kind: CreatureKind) -> Option<Breather> {
    match kind {
        CreatureKind::Dragon => Some(Breather {
            share: 1000,
            mouths: 1,
            reach: 7 * CELL_SPAN as u64,
            // 25°.
            half: (TURN * 25 / 360) as u16,
            skill: 50,
        }),
        CreatureKind::Drake => Some(Breather {
            share: 500,
            mouths: 1,
            reach: 5 * CELL_SPAN as u64,
            // 25°.
            half: (TURN * 25 / 360) as u16,
            skill: 30,
        }),
        _ => None,
    }
}

/// What the creature `id` of `kind` breathes from this mouth (0 the first),
/// if it does: rolled from its id apart from everything else rolled for it,
/// so nothing about its looks tells. All of its mouths breathe or none, but
/// not always the same.
pub fn breath_of(kind: CreatureKind, id: Id, mouth: u8) -> Option<BreathKind> {
    let breather = breather(kind)?;
    let seed = id.seed().derive("breath");
    if mouth >= breather.mouths || seed.rng().range_u64(0, 1000) >= breather.share {
        return None;
    }
    let mut rng = seed.derive("mouth").rng();
    let mut kind = BreathKind::Fire;
    for _ in 0..=mouth {
        kind = BreathKind::ALL[rng.range_u64(0, BreathKind::ALL.len() as u64) as usize];
    }
    Some(kind)
}

/// What a creature's breath is strong by: its body, not its mind, so its
/// Toughness stands for every attribute the effects lean on.
pub fn breath_attributes(attributes: &Attributes) -> Attributes {
    Attributes::all(attributes.toughness)
}
