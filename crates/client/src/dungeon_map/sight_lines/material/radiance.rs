//! A surface lit by radiance cascades (`common::RadianceLit`) in place of the
//! cell light: floors by the light from every way, upright faces by what
//! comes towards them, the sky's light included (`sight_mask.wesl`'s
//! `lit_by_radiance`).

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

    /// Where radiance's light lies (`radiance_floors::ProbeGrid`): its
    /// corner and size in drawing-origin world `x` and `z`.
    pub fn place_radiance(&mut self, min: Vec2, size: Vec2) {
        let per_unit = size.max(Vec2::ONE).recip();
        self.params.radiance_place = Vec4::new(min.x, min.y, per_unit.x, per_unit.y);
    }

    /// The sky's light on open ground now (`radiance_floors::Daylight`):
    /// nothing lit is brighter than full light unless the sky is.
    pub fn set_sky(&mut self, sky: Vec3) {
        self.params.sky = sky.extend(0.0);
    }
}
