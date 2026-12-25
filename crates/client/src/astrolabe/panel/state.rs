//! What the panel keeps while it is open.

use bevy::prelude::*;
use shared::hall::GateCode;
use shared::protocol::BeyondNews;

use super::longer::Longer;

/// The panel, if it is open.
#[derive(Resource, Default)]
pub(in crate::astrolabe) struct Panel(pub(in crate::astrolabe) Option<Open>);

pub(in crate::astrolabe) struct Open {
    /// Its document.
    pub(super) document: Entity,
    pub(super) more: More,
    /// The server refused what was last asked.
    pub(super) refused: bool,
    /// What came of dialling the longer address as it is.
    pub(super) answer: Option<BeyondNews>,
    /// What is on show, so that only changes are made.
    pub(super) shown: Option<super::show::Shown>,
    /// The planets listed, by seed, in the list's order.
    pub(super) planets: Vec<u32>,
}

/// What is shown under the address.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum More {
    #[default]
    Nothing,
    /// The planets visited.
    Planets,
    /// The runes the one at `at` of `code` could be: gone once the address is
    /// another.
    Runes { at: usize, code: GateCode },
    /// An address longer than a gate's, being put together.
    Longer(Longer),
}

impl Open {
    pub(super) fn new(document: Entity) -> Self {
        Self {
            document,
            more: More::Nothing,
            refused: false,
            answer: None,
            shown: None,
            planets: Vec::new(),
        }
    }

    /// The planet at this place in the list.
    pub(super) fn planet(&self, at: usize) -> Option<u32> {
        self.planets.get(at).copied()
    }
}
