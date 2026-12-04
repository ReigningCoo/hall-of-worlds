//! Jewellery's own tools (jewellery plan PR 5): the Jeweller's Hammer with
//! its ring mandrel, the Pliers, the Blowpipe, the Graver with its pitch
//! bowl and the Burnisher with a pusher, built in millimetres with the
//! weapons' kit (`ranged::model`) and fitted to their cells in proportion,
//! as Tailoring's are. They lie in the picture's plane, and lie flat on a
//! Jeweller's Bench (`bench_parts`). Smithing's Crucible and Draw Plate are
//! drawn by `smithing.rs`. Steel, beech, brass, bone and pitch.

use bevy::prelude::*;
use shared::item::ItemKind;
use shared::material::Material;

use super::Part;
use crate::item_art::armour::matte;
use crate::item_art::ranged::fit::Fit;
use crate::item_art::ranged::model::{Model, Stuff};
use crate::item_art::ranged::stuff::look_of;

mod hammer;
mod small;

/// Every one of Jewellery's own tools, drawn here.
#[cfg(test)]
pub(super) const JEWELLERY_TOOLS: [ItemKind; 5] = [
    ItemKind::JewellersHammer,
    ItemKind::Pliers,
    ItemKind::Blowpipe,
    ItemKind::Graver,
    ItemKind::Burnisher,
];

/// Whether `kind` is one of Jewellery's own tools.
pub(super) fn is_jewellery(kind: ItemKind) -> bool {
    kind.is_jewellery_tool()
}

/// The model of a tool of `kind`, lying in the picture's plane (x across,
/// y up, z to the camera).
pub(super) fn build(kind: ItemKind) -> Model {
    match kind {
        ItemKind::JewellersHammer => hammer::hammer(),
        ItemKind::Pliers => small::pliers(),
        ItemKind::Blowpipe => small::blowpipe(),
        ItemKind::Graver => small::graver(),
        _ => small::burnisher(),
    }
}

/// What each stuff is drawn in: steel (the Burnisher's polished bright),
/// beech handles, a brass Blowpipe, bone, black pitch.
fn material(kind: ItemKind, stuff: Stuff) -> StandardMaterial {
    match stuff {
        Stuff::Main => super::woodwork::steel(kind != ItemKind::Pliers),
        Stuff::Metal => look_of(Material::Brass, None),
        Stuff::Light => matte(Color::srgb(0.88, 0.84, 0.72), 0.5),
        Stuff::Dark => StandardMaterial {
            base_color: Color::srgb(0.08, 0.07, 0.06),
            perceptual_roughness: 0.3,
            reflectance: 0.3,
            ..default()
        },
        Stuff::Leather => matte(Color::srgb(0.36, 0.24, 0.15), 0.8),
        Stuff::Second => look_of(Material::Oak, None),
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
    let cells = super::cells(kind);
    crate::item_art::ranged::parts(&build(kind), cells, Fit::Even, paint, meshes, materials)
}

/// A tool as a Jeweller's Bench shows it (`tool_pieces`), in the pictures'
/// units: lying flat, face up.
pub(super) fn bench_parts(
    kind: ItemKind,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) -> Vec<Part> {
    let flat = Transform::from_rotation(Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2));
    let parts = picture_parts(kind, meshes, materials);
    parts
        .into_iter()
        .map(|part| Part {
            transform: flat * part.transform,
            ..part
        })
        .collect()
}

#[cfg(test)]
mod tests;
