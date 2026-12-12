//! Potions' moving liquids (`assets/shaders/potion_liquid.wesl`): the bottle's
//! picture stays still, and what moves in its liquid (fizz, bubbles, sparkles,
//! the swirl and blobs) is drawn over it by a child node filling the picture.
//! The shader keeps time by Bevy's own clock (`globals.time`), so the materials
//! never change from frame to frame (changing them each frame made the web build
//! make new buffers); only Reduce Motion changes them, stilling them all.

use std::collections::HashMap;

use bevy::asset::RenderAssetUsages;
use bevy::prelude::*;
use bevy::render::render_resource::{
    AsBindGroup, Extent3d, ShaderType, TextureDimension, TextureFormat,
};
use bevy::shader::ShaderRef;

use crate::common::Preferences;
use crate::item_art::{ItemPicture, LIQUID_MASK_PIXELS, LiquidMotion, Look, liquid_motion};

/// Registers the material and its systems.
pub(super) fn add(app: &mut App) {
    app.init_resource::<LiquidMotions>()
        .add_plugins(UiMaterialPlugin::<LiquidMotionMaterial>::default())
        .add_systems(Update, (give_liquid_motion, follow_reduce_motion));
}

/// On the node drawing a picture's moving liquid.
#[derive(Component)]
struct LiquidOverlay;

/// Order matches `struct Motion` in the shader; each field a `vec4`, so its size
/// is a multiple of 16 bytes, as WebGL 2 wants.
#[derive(ShaderType, Clone, Copy, Debug, Default)]
struct MotionParams {
    main: Vec4,
    second: Vec4,
    blob: Vec4,
    /// The share of the picture the liquid reaches: left, top, right, bottom.
    area: Vec4,
    /// 1 for each that moves: fizz, bubbles, sparkles, swirl.
    features: Vec4,
    /// Blobs (1 or 0), the liquid's seed, 1 to hold still, unused.
    more: Vec4,
}

#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
struct LiquidMotionMaterial {
    #[uniform(0)]
    params: MotionParams,
    #[texture(1)]
    #[sampler(2)]
    mask: Handle<Image>,
}

impl UiMaterial for LiquidMotionMaterial {
    fn fragment_shader() -> ShaderRef {
        "shaders/potion_liquid.wesl".into()
    }
}

/// What has been made: a material for each look of bottle with a moving
/// liquid, none for the rest, so each is worked out once.
#[derive(Resource, Default)]
struct LiquidMotions {
    made: HashMap<Look, Option<Handle<LiquidMotionMaterial>>>,
}

fn flag(on: bool) -> f32 {
    if on { 1.0 } else { 0.0 }
}

fn colour(colour: Color) -> Vec4 {
    LinearRgba::from(colour).to_vec4()
}

/// The mask as an image, white where the liquid is.
fn mask_image(mask: &[u8]) -> Image {
    let data = mask.iter().flat_map(|&m| [255, 255, 255, m]).collect();
    Image::new(
        Extent3d {
            width: LIQUID_MASK_PIXELS as u32,
            height: LIQUID_MASK_PIXELS as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8Unorm,
        RenderAssetUsages::default(),
    )
}

fn material(motion: LiquidMotion, still: bool, images: &mut Assets<Image>) -> LiquidMotionMaterial {
    let area = motion.area;
    LiquidMotionMaterial {
        params: MotionParams {
            main: colour(motion.main),
            second: colour(motion.second),
            blob: colour(motion.blob),
            area: Vec4::new(area.min.x, area.min.y, area.max.x, area.max.y),
            features: Vec4::new(
                flag(motion.fizz),
                flag(motion.bubbles),
                flag(motion.sparkles),
                flag(motion.swirl),
            ),
            more: Vec4::new(flag(motion.blobs), motion.seed as f32, flag(still), 0.0),
        },
        mask: images.add(mask_image(&motion.mask)),
    }
}

/// Lays a moving liquid over each new picture of a potion that has one.
fn give_liquid_motion(
    new: Query<(Entity, &ItemPicture), Added<ItemPicture>>,
    mut motions: ResMut<LiquidMotions>,
    preferences: Res<Preferences>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<LiquidMotionMaterial>>,
    mut commands: Commands,
) {
    for (entity, picture) in &new {
        if !matches!(
            picture.look,
            Look::Bottle {
                liquid: Some(_),
                ..
            }
        ) {
            continue;
        }
        let still = preferences.graphics.reduce_motion;
        let made = motions.made.entry(picture.look.clone()).or_insert_with(|| {
            liquid_motion(&picture.look)
                .map(|motion| materials.add(material(motion, still, &mut images)))
        });
        let Some(handle) = made.clone() else {
            continue;
        };
        // Quietly skipped if the picture is gone before this lands, as a node
        // may be despawned in the same frame (`give_auras`' `try_insert`).
        commands
            .entity(entity)
            .queue_silenced(move |mut picture: EntityWorldMut| {
                picture.with_child((
                    LiquidOverlay,
                    Node {
                        position_type: PositionType::Absolute,
                        width: percent(100.0),
                        height: percent(100.0),
                        ..default()
                    },
                    MaterialNode(handle),
                ));
            });
    }
}

/// Stills or frees every moving liquid when Reduce Motion is changed.
fn follow_reduce_motion(
    preferences: Res<Preferences>,
    motions: Res<LiquidMotions>,
    mut materials: ResMut<Assets<LiquidMotionMaterial>>,
) {
    if !preferences.is_changed() {
        return;
    }
    let still = flag(preferences.graphics.reduce_motion);
    for handle in motions.made.values().flatten() {
        // Looked at first, so a material is only changed when it must be.
        if materials
            .get(handle)
            .is_some_and(|m| m.params.more.z != still)
            && let Some(mut material) = materials.get_mut(handle)
        {
            material.params.more.z = still;
        }
    }
}
