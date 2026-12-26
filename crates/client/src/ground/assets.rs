//! What bags are drawn with: meshes, the weave picture, and sparkles' sizes.

use bevy::asset::RenderAssetUsages;
use bevy::image::{ImageAddressMode, ImageSampler, ImageSamplerDescriptor};
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, Face, TextureDimension, TextureFormat};
use shared::cask::{CaskLook, CaskSize, WOODS};
use shared::ground::Load;
use std::collections::BTreeMap;

use super::bag::{Model, Size, size_of};
use super::{
    BagAssets, BagMeshes, LOWEST_SPARKLE, MemoryPair, SPARKLE, SPARKLE_SCALE, STAR_EDGE,
    STAR_HOVER_OUTLINE, STAR_LONG, STAR_OUTLINE, STAR_SHORT, WEAVE_PIXELS,
};
use crate::common::{CasterMaterial, ModelMaterial, lit_material};
use crate::view3d::XrayMaterial;

/// How big the sparkle of a bag of this size is drawn.
pub(super) fn sparkle_scale(size: Size) -> f32 {
    SPARKLE_SCALE * size.scale
}

/// How far up the sparkle of a bag of this size stands.
pub(super) fn sparkle_up(size: Size) -> f32 {
    (size.height * 0.85).max(LOWEST_SPARKLE * size.scale)
}

pub(super) fn to_mesh(model: Model) -> Mesh {
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, model.positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, model.normals)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, model.uvs)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, model.colours)
    .with_inserted_indices(Indices::U32(model.indices))
}

/// Canvas: threads over and under, near enough white for its colour to come from the
/// mesh, drawn here so there is no file to ship for it.
pub(super) fn weave_picture() -> Image {
    let mut bytes = Vec::with_capacity(WEAVE_PIXELS * WEAVE_PIXELS * 4);
    for y in 0..WEAVE_PIXELS {
        for x in 0..WEAVE_PIXELS {
            let over = (x / 2 + y / 2).is_multiple_of(2);
            let edge = if over { x % 2 == 0 } else { y % 2 == 0 };
            let shade = match (over, edge) {
                (true, false) => 255,
                (false, false) => 228,
                (_, true) => 200,
            };
            bytes.extend([shade, shade, shade, 255]);
        }
    }
    let mut image = Image::new(
        Extent3d {
            width: WEAVE_PIXELS as u32,
            height: WEAVE_PIXELS as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        bytes,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::Repeat,
        address_mode_v: ImageAddressMode::Repeat,
        ..default()
    });
    image
}

/// A look's meshes: lit and remembered, its outlines and its sparkle's.
fn meshes_of(
    load: Load,
    model: Model,
    for_outline: &Model,
    meshes: &mut Assets<Mesh>,
) -> BagMeshes {
    let scale = sparkle_scale(size_of(load));
    let star_outline = super::bag::star(STAR_LONG, STAR_SHORT, STAR_OUTLINE / scale);
    let star_hover_outline = super::bag::star(STAR_LONG, STAR_SHORT, STAR_HOVER_OUTLINE / scale);
    BagMeshes {
        remembered: meshes.add(to_mesh(model.sepia_copy())),
        outline: meshes.add(to_mesh(super::bag::outline(for_outline))),
        hover_outline: meshes.add(to_mesh(super::bag::hover_outline(for_outline))),
        lit: meshes.add(to_mesh(model)),
        star_outline: meshes.add(to_mesh(star_outline)),
        star_hover_outline: meshes.add(to_mesh(star_hover_outline)),
    }
}

/// Makes a log pile's, ammunition's, a shield's or a heap of coins' meshes the
/// first time one is seen: there are too many woods, makes and shields to make them all at
/// the start. Shields facing every way share theirs (`shield::mesh_key`).
pub(super) fn ensure_meshes(assets: &mut BagAssets, meshes: &mut Assets<Mesh>, load: Load) {
    let load = super::shield::mesh_key(load);
    let (lit, for_outline) = match load {
        _ if assets.bags.contains_key(&(load, 0)) => return,
        Load::Logs { wood, count } => super::logs::log_models(wood, count),
        Load::Ammo { .. } => super::ammo::ammo_models(load),
        Load::Shield(_) => super::shield::shield_models(load),
        Load::Coins => super::coins::heap_models(),
        _ => return,
    };
    let made = meshes_of(load, lit, &for_outline, meshes);
    assets.bags.insert((load, 0), made);
}

/// What remembered bags are drawn with, unlit: indoors and in the open.
fn memory_pair(
    picture: Option<Handle<Image>>,
    materials: &mut Assets<StandardMaterial>,
) -> MemoryPair {
    let material = StandardMaterial {
        base_color_texture: picture,
        unlit: true,
        ..default()
    };
    MemoryPair {
        inside: materials.add(material.clone()),
        outside: materials.add(material),
    }
}

pub(super) fn make_assets(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
    mut xray: ResMut<Assets<XrayMaterial>>,
    mut lit_materials: ResMut<Assets<ModelMaterial>>,
    caster: Res<CasterMaterial>,
) {
    let mut bags = BTreeMap::new();
    let casks = CaskSize::ALL.into_iter().flat_map(|size| {
        WOODS.map(|wood| {
            let (lit, for_outline) = super::cask::cask_models(CaskLook { size, wood });
            (Load::Cask(CaskLook { size, wood }), 0, lit, for_outline)
        })
    });
    let looks = Load::ALL.into_iter().flat_map(|load| {
        (0..super::bag::VARIETIES).map(move |variety| {
            let model = super::bag::bag(load, variety);
            let for_outline = model.clone();
            (load, variety, model, for_outline)
        })
    });
    for (load, variety, model, for_outline) in looks.chain(casks) {
        let made = meshes_of(load, model, &for_outline, &mut meshes);
        bags.insert((load, variety), made);
    }
    let weave = images.add(weave_picture());
    commands.insert_resource(BagAssets {
        bags,
        caster: caster.clone(),
        star: meshes.add(to_mesh(super::bag::star(STAR_LONG, STAR_SHORT, 0.0))),
        lit: lit_materials.add(lit_material(StandardMaterial {
            base_color_texture: Some(weave.clone()),
            perceptual_roughness: 0.95,
            ..default()
        })),
        remembered: memory_pair(Some(weave), &mut materials),
        cask_lit: lit_materials.add(lit_material(StandardMaterial {
            perceptual_roughness: 0.75,
            ..default()
        })),
        log_lit: lit_materials.add(lit_material(StandardMaterial {
            perceptual_roughness: 0.95,
            reflectance: 0.1,
            ..default()
        })),
        coin_lit: lit_materials.add(lit_material(StandardMaterial {
            perceptual_roughness: 0.35,
            metallic: 0.3,
            ..default()
        })),
        cask_remembered: memory_pair(None, &mut materials),
        sparkle: materials.add(StandardMaterial {
            base_color: SPARKLE,
            unlit: true,
            ..default()
        }),
        // Drawn from inside, so only what stands out past the bag shows.
        outline: materials.add(StandardMaterial {
            base_color: Color::BLACK,
            unlit: true,
            cull_mode: Some(Face::Front),
            ..default()
        }),
        star_edge: materials.add(StandardMaterial {
            base_color: STAR_EDGE,
            unlit: true,
            cull_mode: None,
            ..default()
        }),
        xray_fill: xray.add(XrayMaterial::white_fill()),
        xray_outline: xray.add(XrayMaterial::white_outline()),
    });
}
