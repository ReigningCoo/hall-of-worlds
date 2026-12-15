//! Putting a fire out by hand (FAB menu plan PR 4, owner, 2026-12-15): it
//! stops at once, so no more fuel burns and its light and noise end; the
//! piece burning is lost as Ash with the burnt ones, and the pieces not yet
//! caught are left as kindling.

use super::{Campfire, burn_seconds};
use crate::material::{Material, WOODS};

/// What is left of a fire put out.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PutOut {
    /// Ash items: the burnt pieces and the one burning.
    pub ash: u32,
    /// The pieces not yet caught, by wood, in the order they were fed, each
    /// wood once with its count.
    pub kindling: Vec<(Material, u32)>,
}

impl Campfire {
    /// Puts it out at `now`: what is left, or `None` if it has burnt out.
    pub fn extinguish(&self, now: u64) -> Option<PutOut> {
        if !self.is_lit(now) {
            return None;
        }
        let mut fire = self.clone();
        fire.settle(now);
        // After settling, the first piece is the one burning.
        let mut kindling: Vec<(Material, u32)> = Vec::new();
        for i in 1..fire.burns.len() {
            let wood = fire.wood_of(i);
            match kindling.iter_mut().find(|(w, _)| *w == wood) {
                Some((_, count)) => *count += 1,
                None => kindling.push((wood, 1)),
            }
        }
        Some(PutOut {
            ash: fire.burnt + 1,
            kindling,
        })
    }

    /// Piece `i`'s wood (in `burns`' order): as fed, or for a fire saved
    /// before woods were kept, the first wood burning as long, else oak.
    pub fn wood_of(&self, i: usize) -> Material {
        if self.woods.len() == self.burns.len() {
            return self.woods[i];
        }
        let burns = self.burns[i];
        (WOODS.iter())
            .map(|wood| wood.material)
            .find(|&wood| burn_seconds(wood) == burns)
            .unwrap_or(Material::Oak)
    }
}
