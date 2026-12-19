//! A surface lit by radiance cascades (`common::RadianceLit`) in place of the
//! cell light's lamps: floors by the light from every way, upright faces by
//! what comes towards them, both over the outside's light from a picture of
//! grid corners (`sight_mask.wesl`'s `lit_by_radiance`).

use bevy::prelude::*;

use super::SightMask;
use crate::common::RadianceLit;

/// Which of a surface's faces radiance lights. Values match `sight_mask.wesl`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Takes {
    /// Every face: those facing up by the light where they are, upright ones
    /// by the light towards them (floors, ground, furniture).
    All,
    /// Upright faces only: the tops keep the cell light (walls, doors,
    /// frames), as inside a wall there is no light to read.
    Upright,
}

impl Takes {
    fn value(self) -> f32 {
        match self {
            Self::All => 1.0,
            Self::Upright => 2.0,
        }
    }

    /// Whether a face with this normal takes radiance's light.
    pub fn takes(self, normal: Vec3) -> bool {
        self == Self::All || is_upright(normal)
    }
}

/// Whether a face stands upright, as the shader tells (`UPRIGHT`).
pub fn is_upright(normal: Vec3) -> bool {
    normal.y.abs() < 0.5
}

impl SightMask {
    /// Lights the surface's `takes` faces from radiance cascades, or all of
    /// it by the vertex colours again (`None`).
    pub fn set_light(&mut self, lit: Option<&RadianceLit>, takes: Takes) {
        let params = &mut self.params;
        match lit {
            Some(lit) => {
                params.radiance = takes.value();
                params.rays_read =
                    Vec4::new(lit.tile.x as f32, lit.tile.y as f32, lit.gain, lit.least);
                self.light = Some(lit.light.clone());
                self.rays = Some(lit.rays.clone());
            }
            None => {
                params.radiance = 0.0;
                self.light = None;
                self.rays = None;
            }
        }
    }

    /// The outside's light at each grid corner, and where its first texel is
    /// drawn (world `x` and `z`), or none.
    pub fn set_outdoor(&mut self, outdoor: Option<(Handle<Image>, Vec2)>) {
        let place = outdoor.as_ref().map_or(Vec2::ZERO, |(_, place)| *place);
        self.params.outdoor_place = place.extend(0.0).extend(0.0);
        self.outdoor = outdoor.map(|(picture, _)| picture);
    }
}
