//! World Gates' pictures on the maps: their models drawn as pois' are, a dark
//! gate's charred, and a recovering one's charred down one side.

use shared::dark_gate::GateState;
use shared::hall::GatePlace;

use super::gates::gate_model;
use crate::common::BrokenGates;

/// How charred a gate is drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Charred {
    No,
    Half,
    All,
}

/// One gate's picture: the Hall gate it leads to (`GatePlace::number`) and
/// how broken it is, as far as the player can tell from where they are.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GatePicture {
    place: u32,
    charred: Charred,
}

impl GatePicture {
    pub fn of(place: u32, broken: &BrokenGates) -> Self {
        let charred = match broken.0.get(&place).map(|gate| gate.state) {
            None | Some(GateState::Working) => Charred::No,
            Some(GateState::Recovering { .. }) => Charred::Half,
            Some(GateState::Dark) => Charred::All,
        };
        Self { place, charred }
    }

    /// Every broken gate's near: the maps are drawn again when these change.
    pub fn all(broken: &BrokenGates) -> Vec<Self> {
        broken
            .0
            .keys()
            .map(|&place| Self::of(place, broken))
            .collect()
    }

    /// Its name in `minimap`'s store of pictures.
    pub fn name(&self) -> String {
        format!("gate:{}:{:?}", self.place, self.charred)
    }

    /// Its pixels, `size` across.
    pub fn draw(&self, size: u32) -> Vec<u8> {
        gate_model(GatePlace::from_number(self.place), |corners| {
            match self.charred {
                Charred::No => false,
                Charred::Half => corners.iter().map(|corner| corner.x).sum::<f32>() < 0.0,
                Charred::All => true,
            }
        })
        .picture(size)
    }
}

#[cfg(test)]
mod tests;
