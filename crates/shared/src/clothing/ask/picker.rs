//! `Picker`: what a garment's roll picks each option through (tailoring
//! plan PR 3b). It draws as `Rng::pick_weighted` does, keeps to the value a
//! design asked (drawing the same numbers, so nothing after it changes), and
//! notes each option's values that could come up, for the Designs panel.

use std::fmt::Debug;

use super::{GarmentAsk, GarmentOpt};
use crate::rng::Rng;

/// One option as it was offered: the places and names of the values that
/// could come up given the choices before it, and the one picked.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Offer {
    pub opt: GarmentOpt,
    pub values: Vec<(u8, String)>,
    pub picked: u8,
}

/// Picks a garment's options.
pub struct Picker<'a> {
    pub rng: &'a mut Rng,
    asked: GarmentAsk,
    refused: Option<GarmentOpt>,
    offers: Vec<Offer>,
}

impl<'a> Picker<'a> {
    /// Picking as usual, keeping to `asked`.
    pub fn new(rng: &'a mut Rng, asked: GarmentAsk) -> Self {
        Self {
            rng,
            asked,
            refused: None,
            offers: Vec::new(),
        }
    }

    /// One option from its table: the value asked if it can come up, else
    /// a weighted roll (noting the first option that couldn't be kept to).
    pub fn one<T: Copy + Debug>(&mut self, opt: GarmentOpt, table: &[(T, u64)]) -> T {
        let mut options = table.to_vec();
        if let Some(wanted) = self.asked.get(opt) {
            match options.get(usize::from(wanted)) {
                Some(&(_, weight)) if weight > 0 => {
                    for (at, (_, weight)) in options.iter_mut().enumerate() {
                        if at != usize::from(wanted) {
                            *weight = 0;
                        }
                    }
                }
                _ => {
                    self.refused.get_or_insert(opt);
                }
            }
        }
        let picked = self.rng.pick_weighted(&options);
        let values = (table.iter().enumerate())
            .filter(|(_, (_, weight))| *weight > 0)
            .map(|(at, (value, _))| (at as u8, format!("{value:?}")))
            .collect::<Vec<_>>();
        let at = values
            .iter()
            .find(|(_, name)| *name == format!("{picked:?}"))
            .map_or(0, |&(at, _)| at);
        self.offers.push(Offer {
            opt,
            values,
            picked: at,
        });
        picked
    }

    /// The first option asked that couldn't be kept to.
    pub fn refused(&self) -> Option<GarmentOpt> {
        self.refused.or_else(|| {
            (self.asked.iter()).find_map(|(opt, _)| {
                (!self.offers.iter().any(|offer| offer.opt == opt)).then_some(opt)
            })
        })
    }

    /// Every option offered, in the order picked.
    pub fn offers(self) -> Vec<Offer> {
        self.offers
    }
}
