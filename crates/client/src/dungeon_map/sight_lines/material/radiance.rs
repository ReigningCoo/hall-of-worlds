//! A surface lit by radiance cascades (`common::RadianceLit`): floors by the
//! light from every way, upright faces by what comes towards them, the sky's
//! light included (`sight_mask.wesl`'s `lit_by_radiance`).

use bevy::prelude::*;

use super::SightMask;
use crate::common::RadianceLit;

/// Which of a surface's faces radiance lights. Values match `sight_mask.wesl`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Takes {
    /// Every face: those facing up by the light where they are, upright ones
    /// by the light towards them (floors, ground, furniture).
    All,
    /// Upright faces by the light towards them, tops by the brightest light
    /// beside them (walls, doors, frames), as inside a wall there is no
    /// light to read.
    Upright,
    /// By the sky's light alone (roofs, mill sails): over the rooms below.
    Sky,
}

impl Takes {
    fn value(self) -> f32 {
        match self {
            Self::All => 1.0,
            Self::Upright => 2.0,
            Self::Sky => 3.0,
        }
    }
}

impl SightMask {
    /// Lights the surface from radiance cascades as `takes` says, or by its
    /// vertex colours alone (`None`: the Hall of Worlds).
    pub fn set_light(&mut self, lit: Option<&RadianceLit>, takes: Takes) {
        let params = &mut self.params;
        match lit {
            Some(lit) => {
                params.radiance = takes.value();
                params.rays_read =
                    Vec4::new(lit.tile.x as f32, lit.tile.y as f32, lit.gain, lit.least);
                params.sky.w = if lit.packed { 1.0 } else { 0.0 };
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
        self.params.sky = sky.extend(self.params.sky.w);
    }

    /// What the sun's or a moon's shadow takes from the sky's light where it
    /// falls (`sun_shadows::SunShade`); nothing: no shadows are looked for.
    pub fn set_sun_shade(&mut self, taken: Vec3) {
        self.params.sun_shade = taken.extend(0.0);
    }

    /// Takes `other`'s radiance light, sky and place as they are (grass
    /// lit as the ground under it).
    pub fn light_like(&mut self, other: &SightMask) {
        let (params, from) = (&mut self.params, &other.params);
        params.radiance = from.radiance;
        params.rays_read = from.rays_read;
        params.sky = from.sky;
        params.sun_shade = from.sun_shade;
        params.radiance_place = from.radiance_place;
        self.light.clone_from(&other.light);
        self.rays.clone_from(&other.rays);
    }

    /// Whether radiance lights the surface.
    pub fn radiance_lit(&self) -> bool {
        self.params.radiance > 0.5
    }
}
