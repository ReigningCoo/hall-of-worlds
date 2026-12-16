//! Parts taken from corpses (butchered parts plan PR 2): cuts of meat by
//! their shape, tinted by the kind of meat (`cut.rs`, `colour.rs`, drawn by
//! `joints.rs`, `pieces.rs` and `birds.rs`), and hides folded with their hair,
//! fur, fleece or scales up in the animal's coat (`hide.rs`); PR 3: organs
//! (`organs.rs`, drawn by `offal.rs`, `insides.rs` and `bits.rs`), fats
//! (`fats.rs`) and other parts (`others.rs`, hair, fleece, feathers and down
//! in the coat by `coats.rs`), each looking like what was taken out. Built in
//! about a 2 × 1 frame, then fitted to the item's cells.

mod birds;
mod bits;
mod coats;
mod colour;
mod cut;
mod fats;
mod hide;
mod insides;
mod joints;
mod look;
mod offal;
mod organs;
mod others;
mod pieces;
mod shapes;

use bevy::prelude::*;
use shared::herb::Rgb;

use super::herb::kit::Kit;
use super::{OUTLINE_PIXELS, Part, VIEW_WIDTH};

pub use cut::Cut;
pub use look::{ButcheredLook, Coat, Drawing};
pub use organs::Organ;

/// The colours a part is drawn in.
pub(super) struct Paints {
    pub meat: Handle<StandardMaterial>,
    pub fat: Handle<StandardMaterial>,
    pub bone: Handle<StandardMaterial>,
    /// A bird's or a pig's skin, a tail's scales: the coat.
    pub skin: Handle<StandardMaterial>,
    /// The coat a shade lighter (when dark) or darker, for its texture.
    pub shade: Handle<StandardMaterial>,
    pub string: Handle<StandardMaterial>,
    pub hoof: Handle<StandardMaterial>,
}

impl Paints {
    fn new(kit: &mut Kit, look: &ButcheredLook) -> Self {
        let colour = |Rgb(r, g, b): Rgb| Color::srgb_u8(r, g, b);
        Self {
            meat: kit.material(colour(look.tint), true),
            fat: kit.material(Color::srgb(0.96, 0.92, 0.84), true),
            bone: kit.material(Color::srgb(0.95, 0.93, 0.85), false),
            skin: kit.material(colour(look.coat), false),
            shade: kit.material(colour(colour::shade_of(look.coat)), false),
            string: kit.material(Color::srgb(0.9, 0.86, 0.74), false),
            hoof: kit.material(Color::srgb(0.3, 0.27, 0.24), true),
        }
    }
}

/// A part's pieces (`Look::Butchered`), against the picture's `VIEW_WIDTH`.
pub(super) fn butchered_parts(
    look: ButcheredLook,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) -> Vec<Part> {
    let (wide, long) = (f32::from(look.cells.0), f32::from(look.cells.1));
    let per_cell = VIEW_WIDTH / wide.max(long);
    // A long cut lies across a square picture's corners.
    let turn = if wide == long { -0.6 } else { 0.0 };
    let mut kit = Kit::new(meshes, materials, 1).turned(turn);
    let paints = Paints::new(&mut kit, &look);
    match look.drawing {
        Drawing::Cut(cut) => {
            if !birds::draw(&mut kit, &paints, cut) && !pieces::draw(&mut kit, &paints, cut) {
                joints::draw(&mut kit, &paints, cut);
            }
        }
        Drawing::Hide(coat) => hide::draw(&mut kit, &look, coat),
        Drawing::Organ(organ) => organs::draw(&mut kit, &paints, organ),
        Drawing::Fat(fat) => fats::draw(&mut kit, fat),
        Drawing::Other(other) => others::draw(&mut kit, &paints, other),
    }
    kit.centre();
    // Room for the black edge, and for the slant the camera looks down at.
    let edge = OUTLINE_PIXELS / 64.0 * per_cell;
    let half = Vec2::new(wide, long) * per_cell / 2.0 - Vec2::splat(edge);
    kit.fill(half * Vec2::new(0.94, 0.74));
    kit.finish()
}

#[cfg(test)]
mod tests;
