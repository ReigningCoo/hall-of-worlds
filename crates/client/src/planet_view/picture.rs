//! A planet's surface as a small picture for others to draw on a globe of
//! their own (the Astrolabe's crystal): the view's own colours, filled the same
//! way, without its relief, gates, moons or camera.

use bevy::prelude::*;
use shared::world::{WorldParams, WorldSeed};
use std::time::Duration;

use super::colour::{Colouring, colour_at};
use super::layer::Layer;
use super::planet::Ground;
use super::texture::{Fill, ground_at, new_texture};
use crate::surface_style::SurfaceStyle;

/// Its size: half a megabyte.
const SIZE: UVec2 = UVec2::new(512, 256);
/// How long a frame may spend filling it.
const FRAME_BUDGET: Duration = Duration::from_millis(2);

/// The whole surface, east-west across and pole to pole down.
pub struct PlanetPicture {
    pub seed: WorldSeed,
    pub image: Handle<Image>,
    /// What it is coloured from, until it is.
    ground: Option<Box<Ground>>,
    fill: Fill,
}

impl PlanetPicture {
    /// The planet's with this seed, empty until `fill`ed.
    pub fn new(seed: WorldSeed, images: &mut Assets<Image>) -> Self {
        let params = WorldParams::from_seed(seed.terrain());
        Self {
            seed,
            image: images.add(new_texture(SIZE)),
            ground: Some(Box::new(Ground::new(params))),
            fill: Fill::default(),
        }
    }

    pub fn is_filled(&self) -> bool {
        self.ground.is_none()
    }

    /// Fills the next rows, as many as fit in a frame's share; once it is
    /// filled, does nothing.
    pub fn fill(&mut self, style: &SurfaceStyle, images: &mut Assets<Image>) {
        let Some(ground) = &self.ground else {
            return;
        };
        let Some(mut image) = images.get_mut(&self.image) else {
            return;
        };
        let Some(data) = image.data.as_mut() else {
            return;
        };
        let width = ground.surface.width();
        let colouring = Colouring {
            layer: Layer::Surface,
            water: ground.params.sea_level,
            broad: true,
        };
        self.fill.colours(FRAME_BUDGET, SIZE, |at, pixels| {
            let at = ground_at(at.x, at.y, SIZE, width);
            let (colour, _) = colour_at(ground, style, colouring, at);
            for pixel in pixels {
                data[pixel * 4..pixel * 4 + 4].copy_from_slice(&colour);
            }
        });
        if self.fill.coloured() {
            self.ground = None;
        }
    }
}

#[cfg(test)]
mod tests;
