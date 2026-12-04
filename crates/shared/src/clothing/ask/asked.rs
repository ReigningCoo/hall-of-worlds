//! `GarmentAsk`: the garment options a design asks for, each by the place
//! of its value in the garment's own table (`Picker::one`), kept small and
//! `Copy` so a `RollRequest` stays so.

use serde::{Deserialize, Serialize};

use super::GarmentOpt;

/// How many options one ask holds (no garment has more than seven).
pub const MOST_ASKED: usize = 8;

/// Options asked for, each with the place of its value in its table.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct GarmentAsk(pub [Option<(GarmentOpt, u8)>; MOST_ASKED]);

impl GarmentAsk {
    /// The value asked for `opt`, if any.
    pub fn get(&self, opt: GarmentOpt) -> Option<u8> {
        self.0
            .iter()
            .flatten()
            .find(|(at, _)| *at == opt)
            .map(|&(_, value)| value)
    }

    /// The same with `opt` asked as `value` (replacing what was), or
    /// unchanged when full.
    pub fn with(mut self, opt: GarmentOpt, value: u8) -> Self {
        if let Some(slot) = self
            .0
            .iter_mut()
            .find(|slot| slot.is_some_and(|(at, _)| at == opt))
        {
            *slot = Some((opt, value));
        } else if let Some(slot) = self.0.iter_mut().find(|slot| slot.is_none()) {
            *slot = Some((opt, value));
        }
        self
    }

    /// The same with `opt` no longer asked.
    pub fn without(mut self, opt: GarmentOpt) -> Self {
        for slot in &mut self.0 {
            if slot.is_some_and(|(at, _)| at == opt) {
                *slot = None;
            }
        }
        self
    }

    /// Every option asked, in order.
    pub fn iter(&self) -> impl Iterator<Item = (GarmentOpt, u8)> + '_ {
        self.0.iter().flatten().copied()
    }

    /// Whether nothing is asked.
    pub fn is_empty(&self) -> bool {
        self.0.iter().all(Option::is_none)
    }

    /// Both asks as one (the Shears' and the Needle's).
    pub fn joined(self, other: GarmentAsk) -> Self {
        other
            .iter()
            .fold(self, |ask, (opt, value)| ask.with(opt, value))
    }
}
