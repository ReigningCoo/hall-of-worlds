//! Glassblowing's and Pottery's tools (glass and pottery plan PR 5): the
//! Glass Pot, Blowing Iron, Jacks and Pontil (`glass.rs`), the Wedging
//! Wire, Turning Tool and Glaze Mop (`pottery.rs`), built in millimetres
//! with the weapons' kit (`ranged::model`) and fitted to their cells, as
//! Jewellery's are. The Glass Pot is built standing and its picture tipped
//! back to show the glowing glass inside; the rest lie in the picture's
//! plane, the long irons squeezed along their length as weapons are. On a
//! bench the Glass Pot stands and the rest lie flat (`bench_parts`).
//! Iron, steel, fireclay, beech, brass, hair and hot glass.

use bevy::prelude::*;
use shared::item::ItemKind;
use shared::material::Material;

use super::Part;
use crate::item_art::armour::matte;
use crate::item_art::ranged::fit::Fit;
use crate::item_art::ranged::model::{Model, Stuff};
use crate::item_art::ranged::stuff::look_of;

mod glass;
mod pottery;

/// Every one of Glassblowing's and Pottery's tools, drawn here.
#[cfg(test)]
pub(super) const GLASS_POTTERY_TOOLS: [ItemKind; 7] = [
    ItemKind::GlassPot,
    ItemKind::BlowingIron,
    ItemKind::Jacks,
    ItemKind::Pontil,
    ItemKind::WedgingWire,
    ItemKind::TurningTool,
    ItemKind::GlazeMop,
];

/// Whether `kind` is one of Glassblowing's or Pottery's tools.
pub(super) fn is_glass_pottery(kind: ItemKind) -> bool {
    kind.is_glassblowing_tool() || kind.is_pottery_tool()
}

/// How far the Glass Pot's picture is tipped back, to show its glass.
const TIP: f32 = 0.55;

/// The model of a tool of `kind` as built: the Glass Pot standing (y up),
/// the rest lying in the picture's plane (x across, y up, z to the camera).
fn build(kind: ItemKind) -> Model {
    match kind {
        ItemKind::GlassPot => glass::glass_pot(),
        ItemKind::BlowingIron => glass::blowing_iron(),
        ItemKind::Jacks => glass::jacks(),
        ItemKind::Pontil => glass::pontil(),
        ItemKind::WedgingWire => pottery::wedging_wire(),
        ItemKind::TurningTool => pottery::turning_tool(),
        _ => pottery::glaze_mop(),
    }
}

/// How its picture is fitted: the long irons as weapons are.
fn fit(kind: ItemKind) -> Fit {
    match kind {
        ItemKind::BlowingIron | ItemKind::Pontil => Fit::Long,
        _ => Fit::Even,
    }
}

/// The model as its picture shows it: the Glass Pot tipped back.
fn picture_model(kind: ItemKind) -> Model {
    let model = build(kind);
    if kind == ItemKind::GlassPot {
        return super::tailoring::turned(model, Quat::from_rotation_x(TIP));
    }
    model
}

/// What each stuff is drawn in: dark iron (the Jacks' and wire's steel
/// brighter), pale fireclay, beech, brass, hot glass, hair and glaze.
fn material(kind: ItemKind, stuff: Stuff) -> StandardMaterial {
    match stuff {
        Stuff::Main => super::woodwork::steel(matches!(
            kind,
            ItemKind::Jacks | ItemKind::WedgingWire | ItemKind::TurningTool
        )),
        Stuff::Second => matte(Color::srgb(0.8, 0.7, 0.55), 0.9),
        Stuff::Metal => look_of(Material::Brass, None),
        // Glass just out of the furnace, glowing.
        Stuff::Leather => StandardMaterial {
            base_color: Color::srgb(1.0, 0.56, 0.16),
            emissive: LinearRgba::rgb(2.2, 0.8, 0.12),
            perceptual_roughness: 0.25,
            ..default()
        },
        Stuff::Feather => matte(Color::srgb(0.42, 0.33, 0.25), 0.95),
        // A celadon glaze, wet on the mop.
        Stuff::Light => StandardMaterial {
            base_color: Color::srgb(0.6, 0.74, 0.62),
            perceptual_roughness: 0.2,
            reflectance: 0.45,
            ..default()
        },
        Stuff::Dark => matte(Color::srgb(0.12, 0.09, 0.08), 0.8),
        _ => look_of(Material::Beech, None),
    }
}

/// A tool's picture (`Look::Tool`), facing the pictures' camera.
pub(super) fn picture_parts(
    kind: ItemKind,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) -> Vec<Part> {
    let paint = |stuff| material(kind, stuff);
    let model = picture_model(kind);
    let cells = super::cells(kind);
    crate::item_art::ranged::parts(&model, cells, fit(kind), paint, meshes, materials)
}

/// A tool as a bench shows it (`tool_pieces`), in the pictures' units: the
/// Glass Pot standing as built, the rest lying flat, face up, their length
/// running from the back of the bench to its front.
pub(super) fn bench_parts(
    kind: ItemKind,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) -> Vec<Part> {
    let paint = |stuff| material(kind, stuff);
    let cells = super::cells(kind);
    let model = build(kind);
    let parts = crate::item_art::ranged::parts(&model, cells, Fit::Even, paint, meshes, materials);
    let place = if kind == ItemKind::GlassPot {
        Transform::IDENTITY
    } else {
        Transform::from_rotation(Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2))
    };
    parts
        .into_iter()
        .map(|part| Part {
            transform: place,
            ..part
        })
        .collect()
}

#[cfg(test)]
mod tests;
