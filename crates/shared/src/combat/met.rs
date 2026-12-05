//! `Met`: what a blow or shot met that can wear (durability plan PR 3): the
//! armour pieces at its place and what each took off, the hardest thing it
//! met, and the shield that kept some of it off. The server wears players'
//! items by it; mobs' gear doesn't wear.

use crate::durability::SOFT;
use crate::id::Id;

/// The most armour pieces at one place counted: one a layer and a spare.
pub const MOST_MET: usize = 6;

/// One armour piece a blow met, and the harm it took off (thousandths of
/// Health).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Layered {
    pub item: Id,
    pub taken: u64,
}

/// What a blow met, kept small enough to copy with its `Hit`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Met {
    /// The worn pieces it met, outermost first.
    pub layers: [Option<Layered>; MOST_MET],
    /// The hardest thing it met (steel 100): armour, a shield, or `SOFT`
    /// flesh. What the weapon wears by.
    pub hardest: u16,
    /// The shield that kept harm off, held or slung.
    pub shield: Option<Id>,
    /// How much it kept off, in thousandths of Health.
    pub blocked: u64,
}

impl Met {
    /// Flesh alone: nothing worn met, no shield.
    pub const FLESH: Self = Self {
        layers: [None; MOST_MET],
        hardest: SOFT,
        shield: None,
        blocked: 0,
    };

    /// With a worn piece met, taking `taken` off: kept while there is room.
    pub fn with_layer(mut self, item: Id, taken: u64) -> Self {
        if let Some(slot) = self.layers.iter_mut().find(|slot| slot.is_none()) {
            *slot = Some(Layered { item, taken });
        }
        self
    }

    /// With something as hard as `hardness` met.
    pub fn meeting(mut self, hardness: u16) -> Self {
        self.hardest = self.hardest.max(hardness);
        self
    }

    /// The worn pieces met.
    pub fn pieces(&self) -> impl Iterator<Item = Layered> + '_ {
        self.layers.iter().flatten().copied()
    }
}

impl Default for Met {
    fn default() -> Self {
        Self::FLESH
    }
}
