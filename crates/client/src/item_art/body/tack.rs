//! Tack drawn on a beast's model (companions' home plan PR 9, `shared::tack`): a
//! collar round its lower neck with a pouch at the throat (`collar.rs`), a pad over its
//! back with an open woven basket either side (`panniers.rs`), or a saddle or a pack
//! frame with saddlebags (`saddle.rs`). All laid on the body's own surface (`fit.rs`),
//! so it fits any beast it may go on; in millimetres, as the body is.

use bevy::prelude::*;
use shared::body::Layout;
use shared::material::Material;
use shared::tack::{Tack, TackForm};

use super::Triangle;
use fit::Fit;

mod basket;
mod collar;
mod fit;
mod frame;
mod panniers;
mod place;
mod saddle;
mod satchel;
mod shapes;
mod sheet;
mod strap;

use basket::basket;
use satchel::satchel;

/// What a part of a piece of tack is made of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::item_art) enum Stuff {
    /// The leather it says it is made of, and a darker one.
    Leather,
    Dark,
    /// Two shades of woven straw.
    Straw,
    DarkStraw,
    /// A pad or a blanket.
    Cloth,
    Wood,
}

impl Stuff {
    pub(in crate::item_art) fn colour(self, form: &TackForm) -> [u8; 3] {
        let leather = match form.leather {
            Material::BuffLeather => [186, 142, 84],
            Material::Suede => [150, 108, 74],
            _ => [116, 66, 34],
        };
        match self {
            Stuff::Leather => leather,
            Stuff::Dark => leather.map(|part| (part as u32 * 11 / 20) as u8),
            Stuff::Straw => [206, 174, 112],
            Stuff::DarkStraw => [162, 126, 72],
            Stuff::Cloth => [126, 50, 42],
            Stuff::Wood => [122, 86, 52],
        }
    }
}

/// What a part moves with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::item_art) enum Hold {
    /// Whole with the trunk or the neck.
    Trunk,
    Neck,
    /// As the skin under it does.
    Skin,
}

/// The parts of a piece of tack.
#[derive(Default)]
pub(in crate::item_art) struct Parts(pub(in crate::item_art) Vec<(Stuff, Hold, Vec<Triangle>)>);

impl Parts {
    /// The triangles of this stuff moving so, to add to.
    pub(in crate::item_art) fn of(&mut self, stuff: Stuff, hold: Hold) -> &mut Vec<Triangle> {
        let at = (self.0.iter())
            .position(|part| (part.0, part.1) == (stuff, hold))
            .unwrap_or_else(|| {
                self.0.push((stuff, hold, Vec::new()));
                self.0.len() - 1
            });
        &mut self.0[at].2
    }
}

/// `form` on a beast of `layout`; nothing on an upright body.
pub(in crate::item_art) fn tack_on(layout: &Layout, form: &TackForm) -> Parts {
    let mut parts = Parts::default();
    if layout.frame().is_some() {
        return parts;
    }
    let fit = Fit::of(layout);
    match form.tack {
        Tack::Collar => collar::build(&mut parts, &fit, layout),
        Tack::Belt => panniers::build(&mut parts, &fit, layout),
        Tack::Saddle => saddle::build(&mut parts, &fit, layout),
    }
    // A body with no one trunk to hold it (a snake's) bends it as its skin.
    if layout.parts.slither {
        for part in &mut parts.0 {
            part.1 = Hold::Skin;
        }
    }
    parts
}

#[cfg(test)]
mod tests;
