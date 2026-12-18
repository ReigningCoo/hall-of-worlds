//! The pictures the passes draw into, kept sized to the tuning.

use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureFormat};

use super::tuning::Tuning;
use super::{MAX_CASCADES, SCENE_PIXELS};

/// Every picture, made once; sizes follow `Tuning`.
#[derive(Resource)]
pub(super) struct Targets {
    /// The surfaces' colours (sRGB, `Rgba8UnormSrgb`).
    pub(super) albedo: Handle<Image>,
    /// Walls black and lights glowing, alpha 1 where something is.
    pub(super) raw: Handle<Image>,
    /// `raw` with walls giving back last frame's light: what rays find.
    pub(super) scene: Handle<Image>,
    /// The jump flood's two pictures, drawn into in turn: the nearest
    /// filled scene pixel to each.
    pub(super) jumps: [Handle<Image>; 2],
    /// Each cascade's atlas: a tile of directions per probe.
    pub(super) cascades: Vec<Handle<Image>>,
    /// The light, a texel per cascade 0 probe.
    pub(super) light: Handle<Image>,
    /// Stands in for the cascade above the top one, which is never read.
    pub(super) none: Handle<Image>,
    /// The tuning the sizes are for.
    sized_for: Option<Tuning>,
}

fn float_target(size: UVec2) -> Image {
    Image::new_target_texture(size.x, size.y, TextureFormat::Rgba16Float, None)
}

/// Makes every picture, a pixel each way until `fit` sizes them.
pub(super) fn make(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    let scene = UVec2::splat(SCENE_PIXELS);
    let mut float = |size| images.add(float_target(size));
    let raw = float(scene);
    let lit = float(scene);
    let jumps = [float(scene), float(scene)];
    let cascades = (0..MAX_CASCADES).map(|_| float(UVec2::ONE)).collect();
    let light = float(UVec2::ONE);
    let none = float(UVec2::ONE);
    let albedo = images.add(Image::new_target_texture(
        SCENE_PIXELS,
        SCENE_PIXELS,
        TextureFormat::Rgba8UnormSrgb,
        None,
    ));
    commands.insert_resource(Targets {
        albedo,
        raw,
        scene: lit,
        jumps,
        cascades,
        light,
        none,
        sized_for: None,
    });
}

/// Resizes the cascades and the light when the tuning changes their sizes.
pub(super) fn fit(
    tuning: Res<Tuning>,
    mut targets: ResMut<Targets>,
    mut images: ResMut<Assets<Image>>,
) {
    let wanted = *tuning;
    let same = |old: &Tuning| {
        (old.probes, old.branching, old.cascades)
            == (wanted.probes, wanted.branching, wanted.cascades)
    };
    if targets.sized_for.as_ref().is_some_and(same) {
        return;
    }
    let mut resize = |handle: &Handle<Image>, size: UVec2| {
        if let Some(mut image) = images.get_mut(handle) {
            image.resize(Extent3d {
                width: size.x.max(1),
                height: size.y.max(1),
                depth_or_array_layers: 1,
            });
        }
    };
    for (i, handle) in targets.cascades.iter().enumerate() {
        let size = if i < wanted.cascades {
            wanted.atlas_of(i)
        } else {
            UVec2::ONE
        };
        resize(handle, size);
    }
    resize(&targets.light, UVec2::splat(wanted.probes));
    targets.sized_for = Some(wanted);
}
