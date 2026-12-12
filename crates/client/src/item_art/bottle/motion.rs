//! `LiquidMotion`: what moves in a bottle's liquid (Agility's fizz, Strength's
//! big bubbles, Mana's and Aura's sparkles, Intellect's swirl, and the lava-lamp
//! blobs of a potion that both helps and harms), its colours, and where the
//! liquid is in the picture. The picture stays still; these are drawn moving
//! over it by a shader (`widgets`' `liquid_motion.rs`), placed from the liquid
//! alone (owner: never the bottle's seed or quality).

use bevy::prelude::*;

use super::super::Look;
use super::liquid::LiquidLook;
use super::liquid_colour::{blob_colour, main_colour, second_colour};
use super::look::BottleLook;
use super::mask::liquid_mask;
use super::profiles::profile;
use super::{Frame, frame, stopper};

/// How many pixels across and down a liquid's mask has.
pub const MASK_PIXELS: usize = 64;

/// What moves in one look of liquid, and where it is.
#[derive(Clone, Debug)]
pub struct LiquidMotion {
    pub fizz: bool,
    pub bubbles: bool,
    pub sparkles: bool,
    pub swirl: bool,
    pub blobs: bool,
    /// The liquid's colour, its second colour (the swirl's) and the blobs'.
    pub main: Color,
    pub second: Color,
    pub blob: Color,
    /// From the liquid alone, for placing things the same in equal liquids.
    pub seed: u32,
    /// How much of each pixel the liquid covers, `MASK_PIXELS` square, rows
    /// from the top (0 to 255).
    pub mask: Vec<u8>,
    /// The share of the picture the liquid reaches across and down.
    pub area: Rect,
}

/// What moves in this look's liquid, or none if it isn't a bottle or nothing
/// in its liquid moves.
pub fn liquid_motion(look: &Look) -> Option<LiquidMotion> {
    let Look::Bottle {
        bottle,
        liquid: Some(liquid),
    } = look
    else {
        return None;
    };
    motion_of(bottle, liquid)
}

fn motion_of(bottle: &BottleLook, liquid: &LiquidLook) -> Option<LiquidMotion> {
    let blobs = liquid.blobs.is_some();
    if !(liquid.fizz || liquid.bubbles || liquid.sparkles || liquid.swirl || blobs) {
        return None;
    }
    let outline = profile(bottle.shape);
    // Only how far the stopper reaches is wanted, to place the bottle as its
    // picture does: its meshes are thrown away.
    let (_, reach) = stopper::stopper_parts(
        bottle.stopper,
        bottle.glass,
        &outline,
        &mut Assets::default(),
        &mut Assets::default(),
    );
    let Frame { fitted, .. } = frame(bottle, &outline, &reach);
    let (mask, area) = liquid_mask(bottle.shape, fitted, MASK_PIXELS);
    let main = main_colour(liquid);
    Some(LiquidMotion {
        fizz: liquid.fizz,
        bubbles: liquid.bubbles,
        sparkles: liquid.sparkles,
        swirl: liquid.swirl,
        blobs,
        main,
        second: second_colour(liquid),
        blob: liquid.blobs.map_or(main, |stat| blob_colour(liquid, stat)),
        seed: (liquid.seed().rng().next_u64() % 10_000) as u32,
        mask,
        area,
    })
}

#[cfg(test)]
mod tests;
