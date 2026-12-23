//! Pictures' meshes and materials shared by all tokens, how big a creature's
//! circle is drawn, and outline widths.

use bevy::platform::collections::HashMap;
use bevy::prelude::*;

use super::super::CAMERA_FOV_DEGREES;
use super::{
    DIAMETER, ICON_ART_PIXELS, ICON_FILE_PIXELS, ICON_GAP_PIXELS, ICON_PIXEL, ICON_SHADOW_PIXELS,
    OUTLINE_PIXELS, XrayMaterial,
};
use shared::creature::Size;

/// The radius of the circle a creature of `size` stands on, in 3D units: to
/// scale by `Size::radius`, Medium's being `DIAMETER / 2`.
pub fn base_radius(size: Size) -> f32 {
    DIAMETER / 2.0 * size.radius() as f32 / Size::Medium.radius() as f32
}

/// The radius of the target ring round a creature whose circle is `radius`:
/// as big, but never smaller than a Small one's, so a tiny creature's body
/// doesn't hide it.
pub(super) fn ring_radius(radius: f32) -> f32 {
    radius.max(base_radius(Size::Small))
}

/// Meshes and materials shared by all tokens' pictures (models have their
/// own, `model`).
#[derive(Resource)]
pub struct TokenAssets {
    /// One square for every icon.
    pub(super) icon_quad: Handle<Mesh>,
    /// One material per icon file, made the first time it is shown.
    pub(super) icon_materials: HashMap<String, Handle<StandardMaterial>>,
    /// Each icon's red silhouette, made the first time it flashes.
    pub(super) flash_icons: HashMap<String, Handle<StandardMaterial>>,
    /// Each icon's x-ray silhouette by attitude, made the first time it shows.
    pub(super) xray_icons: HashMap<(String, usize), Handle<XrayMaterial>>,
}

/// The outline width in grid units that shows as `OUTLINE_PIXELS` in a window
/// `window_height` physical pixels high, seen from `camera_distance`.
pub(super) fn outline_width(window_height: f32, camera_distance: f32) -> f32 {
    // Grid units per pixel at the camera's distance.
    let visible_height = 2.0 * camera_distance * (CAMERA_FOV_DEGREES.to_radians() / 2.0).tan();
    OUTLINE_PIXELS * visible_height / window_height
}

impl TokenAssets {
    /// Where a token's icon anchor (the centre of its main picture) goes,
    /// relative to the ground at the token: standing upright, its feet
    /// `ICON_GAP_PIXELS` above it. `scale` is the icon's size
    /// (`TokenSize::scale`).
    pub fn icon_offset(scale: f32) -> Vec3 {
        let icon_pixel = ICON_PIXEL * scale;
        let feet = ICON_GAP_PIXELS * icon_pixel;
        // From the feet up to the centre of the main picture.
        Vec3::Y * (feet + (ICON_ART_PIXELS / 2.0 - ICON_SHADOW_PIXELS) * icon_pixel)
    }

    /// How an icon anchor turns: upright on the map, turned about the vertical
    /// to face the camera (whose rotation this is). Nothing in the game faces
    /// a way, so pictures always face the screen, but never lean back as the
    /// camera tilts.
    pub fn icon_rotation(camera_rotation: Quat) -> Quat {
        // The quad faces +Z; turn that towards the camera along the ground.
        // The camera never looks straight down, so this is never level.
        let towards_camera = camera_rotation * Vec3::Z;
        Quat::from_rotation_y(towards_camera.x.atan2(towards_camera.z))
    }

    pub fn new(meshes: &mut Assets<Mesh>) -> Self {
        Self {
            icon_quad: meshes.add(Rectangle::from_length(ICON_FILE_PIXELS * ICON_PIXEL)),
            icon_materials: HashMap::default(),
            flash_icons: HashMap::default(),
            xray_icons: HashMap::default(),
        }
    }
}

#[cfg(test)]
mod tests;
