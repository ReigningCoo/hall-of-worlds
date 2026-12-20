//! The fog field's picture for radiance's scene (fog plan PR 6): where it
//! lies and whether any fog is in it, so light dims as it crosses fog and
//! scatters off it (`radiance`'s `fog`).

use bevy::prelude::*;

use super::super::CELL_SIZE;
use super::field::FogField;
use crate::common::DrawnGround;

/// The fog field's picture (a texel a cell, red the thickness, 1 as thick as
/// steam; linear) and the rectangle it covers in world `x` and `z` from the
/// drawing origin, cell edges to cell edges. `written` counts each time the
/// picture changes, so whatever reads it can bind it again.
#[derive(Resource, Clone, Debug, Default, PartialEq)]
pub struct FogPicture {
    pub image: Option<Handle<Image>>,
    pub min: Vec2,
    pub size: Vec2,
    /// Whether any cell has fog: none, and nothing need read it.
    pub any: bool,
    pub written: u32,
}

/// Where the fog's field is made each frame: read the picture after it.
#[derive(SystemSet, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct FogFielded;

/// Tells `FogPicture` the field as it is now.
pub(super) fn show_picture(
    field: Res<FogField>,
    ground: Res<DrawnGround>,
    mut shown: ResMut<FogPicture>,
) {
    let wanted = match field.rect {
        Some(rect) => FogPicture {
            image: field.image.clone(),
            min: (ground.origin.cell(rect.x, rect.y) - Vec2::splat(0.5)) * CELL_SIZE,
            size: Vec2::new(rect.width as f32, rect.height as f32) * CELL_SIZE,
            any: field.any(),
            written: field.written,
        },
        None => FogPicture::default(),
    };
    shown.set_if_neq(wanted);
}
