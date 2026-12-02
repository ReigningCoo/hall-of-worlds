//! A shield standing on the ground as set down (`Load::Shield`, shields plan
//! PR 8): `item_art`'s model standing propped (`placed_shield_pieces`), drawn
//! at casks' scale and turned the way it faces, with outlines grown out from
//! its middle (flattened to its own depth) so they have no cracks.

use bevy::prelude::*;
use shared::facing::Heading;
use shared::ground::Load;
use shared::shield::PlacedShield;

use super::bag::Model;
use crate::item_art::placed_shield_pieces;
use crate::plants::Shell;
use crate::view3d::MODEL_SCALE;

/// World units a millimetre of shield is drawn: as casks are.
const SCALE: f32 = MODEL_SCALE * 1.3;

/// The look its meshes are kept under: every heading drawn with the same
/// meshes, turned as it stands (`turn_of`).
pub(super) fn mesh_key(load: Load) -> Load {
    match load {
        Load::Shield(placed) => Load::Shield(PlacedShield {
            heading: Heading::EAST,
            ..placed
        }),
        _ => load,
    }
}

/// How a shield's model, its face towards +z, is turned to face its way
/// (east is +x, south +z on the map).
pub(super) fn turn_of(load: Load) -> Option<Quat> {
    let Load::Shield(placed) = load else {
        return None;
    };
    let angle = std::f32::consts::FRAC_PI_2 - placed.heading.radians();
    Some(Quat::from_rotation_y(angle))
}

/// Its points in world units, unturned, as one shell.
fn shell_of(placed: &PlacedShield) -> Shell {
    let mut shell = Shell::default();
    for piece in placed_shield_pieces(&placed.form, placed.quality) {
        shell.add(&piece.mesh, piece.place, piece.colour);
    }
    let scale = SCALE * placed.size.quarters() as f32 / 4.0;
    for point in &mut shell.positions {
        *point *= scale;
    }
    shell
}

fn bounds(points: &[Vec3]) -> (Vec3, Vec3) {
    (points.iter()).fold((Vec3::MAX, Vec3::MIN), |(low, high), point| {
        (low.min(*point), high.max(*point))
    })
}

/// How tall a shield of this look stands and how far it reaches from its
/// middle, in world units.
pub(super) fn shield_units(load: Load) -> (f32, f32) {
    let Load::Shield(placed) = load else {
        return (0.0, 0.0);
    };
    let (low, high) = bounds(&shell_of(&placed).positions);
    let reach = (high.x - low.x).max(high.z - low.z) / 2.0;
    (high.y - low.y, reach)
}

/// The shield to draw, and the same with normals pointing out from its
/// middle, to grow its outlines from.
pub(super) fn shield_models(load: Load) -> (Model, Model) {
    let mut lit = Model::default();
    let mut for_outline = Model::default();
    let Load::Shield(placed) = load else {
        return (lit, for_outline);
    };
    let shell = shell_of(&placed);
    let (low, high) = bounds(&shell.positions);
    let middle = (low + high) / 2.0;
    let half = ((high - low) / 2.0).max(Vec3::splat(0.01));
    for ((point, normal), colour) in (shell.positions.iter())
        .zip(&shell.normals)
        .zip(&shell.colours)
    {
        lit.positions.push(point.to_array());
        lit.normals.push(normal.to_array());
        lit.colours.push([colour.x, colour.y, colour.z, 1.0]);
        let outward = ((*point - middle) / half).normalize_or(Vec3::Y);
        for_outline.normals.push(outward.to_array());
    }
    lit.indices = shell.indices;
    lit.uvs = vec![[0.0, 0.0]; lit.positions.len()];
    for_outline.positions = lit.positions.clone();
    for_outline.uvs = lit.uvs.clone();
    for_outline.colours = lit.colours.clone();
    for_outline.indices = lit.indices.clone();
    (lit, for_outline)
}
