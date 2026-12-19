//! The pictures the passes draw into, kept sized to the tuning and the
//! probe grid (`dungeon_map::ProbeGrid`: its probes each way follow the
//! area lit, so the scene and every cascade are resized with it). Light is
//! kept in float pictures, or in 8-bit ones squeezed (`Tuning::packed`)
//! where float ones can't be drawn to.

use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureFormat};

use super::tuning::{Tuning, base_probes};
use super::{MAX_CASCADES, SCENE_PER_PROBE};
use crate::dungeon_map::radiance_floors::ProbeGrid;

/// Every picture, made once; sizes follow `Tuning`.
#[derive(Resource)]
pub(super) struct Targets {
    /// The surfaces' colours (sRGB, `Rgba8UnormSrgb`).
    pub(super) albedo: Handle<Image>,
    /// Walls black and lights glowing, alpha 1 where something is. This and
    /// every picture below but `albedo` are `Rgba16Float`, or with 8-bit
    /// light `Rgba8UnormSrgb` (sRGB keeps dim light finer).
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
    /// The tuning and cascade 0's probes the sizes and formats are for.
    sized_for: Option<(Tuning, UVec2)>,
}

/// The scene's pixels each way for cascade 0's probes.
pub(super) fn scene_pixels(probes: UVec2) -> UVec2 {
    probes * SCENE_PER_PROBE
}

fn float_target(size: UVec2) -> Image {
    Image::new_target_texture(size.x, size.y, TextureFormat::Rgba16Float, None)
}

/// The light's pictures' format.
fn light_format(packed: bool) -> TextureFormat {
    if packed {
        TextureFormat::Rgba8UnormSrgb
    } else {
        TextureFormat::Rgba16Float
    }
}

/// Makes every picture, a pixel each way until `fit` sizes them.
pub(super) fn make(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    let scene = UVec2::ONE;
    let mut float = |size| images.add(float_target(size));
    let raw = float(scene);
    let lit = float(scene);
    let jumps = [float(scene), float(scene)];
    let cascades = (0..MAX_CASCADES).map(|_| float(UVec2::ONE)).collect();
    let light = float(UVec2::ONE);
    let none = float(UVec2::ONE);
    let albedo = images.add(Image::new_target_texture(
        1,
        1,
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

/// Resizes every picture when the tuning or the grid changes their sizes,
/// and makes the light's anew in the other format when 8-bit light is
/// switched (the passes' materials are bound again by `rebind`).
pub(super) fn fit(
    (tuning, grid): (Res<Tuning>, Res<ProbeGrid>),
    mut targets: ResMut<Targets>,
    mut images: ResMut<Assets<Image>>,
) {
    let wanted = *tuning;
    let probes = base_probes(&grid);
    let albedo = targets.albedo.clone();
    let same = |(old, had): &(Tuning, UVec2)| {
        (old.branching, old.cascades, old.packed, *had)
            == (wanted.branching, wanted.cascades, wanted.packed, probes)
    };
    let format = light_format(wanted.packed);
    if targets.sized_for.as_ref().is_some_and(same) {
        return;
    }
    let mut resize = |handle: &Handle<Image>, size: UVec2| {
        if let Some(mut image) = images.get_mut(handle) {
            if handle != &albedo && image.texture_descriptor.format != format {
                *image = Image::new_target_texture(1, 1, format, None);
            }
            image.resize(Extent3d {
                width: size.x.max(1),
                height: size.y.max(1),
                depth_or_array_layers: 1,
            });
        }
    };
    for (i, handle) in targets.cascades.iter().enumerate() {
        let size = if i < wanted.cascades {
            wanted.atlas_of(probes, i)
        } else {
            UVec2::ONE
        };
        resize(handle, size);
    }
    resize(&targets.light, probes);
    resize(&targets.none, UVec2::ONE);
    let scene = scene_pixels(probes);
    for handle in [&targets.albedo, &targets.raw, &targets.scene]
        .into_iter()
        .chain(&targets.jumps)
    {
        resize(handle, scene);
    }
    targets.sized_for = Some((wanted, probes));
}
