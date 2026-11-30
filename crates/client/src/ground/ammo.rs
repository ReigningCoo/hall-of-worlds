//! Ammunition lying on the ground (`Load::Ammo`, ranged weapons plan PR 6):
//! one, two or three of its pieces (`item_art::flying_pieces`) lying flat
//! side by side, a little apart and turned, at the scale shots fly at (small
//! shot made bigger, to be seen); with outlines grown out from each piece's
//! own middle line, so they have no cracks.

use bevy::prelude::*;
use shared::ground::Load;
use shared::id::Id;
use shared::item::Item;
use shared::item_form::ItemForm;
use shared::material::Material;
use shared::ranged::{AmmoForm, AmmoMake};

use super::bag::Model;
use crate::item_art::flying_pieces;
use crate::plants::Shell;
use crate::view3d::MODEL_SCALE;

/// World units a millimetre of ammunition is drawn: as it flies.
const SCALE: f32 = MODEL_SCALE * 1.6;
/// The least a piece is drawn long, in world units.
const SHORTEST: f32 = 2.5;

/// One piece as it lies along +x on the ground (its point that way), in
/// world units, and how thick it is.
fn lying(make: AmmoMake, shaft: Option<Material>) -> (Shell, f32) {
    let mut item = Item::new(Id::NOBODY, make.ammo.kind());
    item.form = Some(ItemForm::Ammo(AmmoForm { make, shaft }));
    let mut shell = Shell::default();
    let laid = Quat::from_rotation_z(-std::f32::consts::FRAC_PI_2);
    for piece in flying_pieces(&item) {
        let place = Transform::from_rotation(laid) * piece.place;
        shell.add(&piece.mesh, place, piece.colour);
    }
    let (low, high) = bounds(&shell.positions);
    let long = (high.x - low.x).max(f32::EPSILON);
    let scale = SCALE.max(SHORTEST / long);
    for point in &mut shell.positions {
        *point = (*point - Vec3::new(0.0, low.y, 0.0)) * scale;
    }
    let thick = ((high.y - low.y).max(high.z - low.z) * scale).max(0.1);
    (shell, thick)
}

fn bounds(points: &[Vec3]) -> (Vec3, Vec3) {
    (points.iter()).fold((Vec3::MAX, Vec3::MIN), |(low, high), point| {
        (low.min(*point), high.max(*point))
    })
}

/// Where each piece of a pile of `count` lies across the ground (along z, in
/// thicknesses) and how far it is turned (radians round y).
fn placed(count: u8) -> Vec<(f32, f32)> {
    match count {
        0 | 1 => vec![(0.0, 0.0)],
        2 => vec![(-1.0, 0.1), (1.0, -0.15)],
        _ => vec![(-2.0, 0.12), (0.0, -0.06), (2.0, 0.2)],
    }
}

/// How tall a pile of this look is and how far it reaches from its middle,
/// in world units.
pub(super) fn ammo_units(load: Load) -> (f32, f32) {
    let Load::Ammo { make, shaft, count } = load else {
        return (0.0, 0.0);
    };
    let (shell, thick) = lying(make, shaft);
    let (low, high) = bounds(&shell.positions);
    let across = thick * f32::from(count.max(1));
    (high.y - low.y, ((high.x - low.x) / 2.0).max(across))
}

/// The pile to draw, and the same with normals pointing out from each
/// piece's middle line, to grow its outlines from.
pub(super) fn ammo_models(load: Load) -> (Model, Model) {
    let mut lit = Model::default();
    let mut for_outline = Model::default();
    let Load::Ammo { make, shaft, count } = load else {
        return (lit, for_outline);
    };
    let (shell, thick) = lying(make, shaft);
    let (low, high) = bounds(&shell.positions);
    let middle_x = (low.x + high.x) / 2.0;
    let radius = thick / 2.0;
    // The middle line, ends kept a radius in, so round shot has a point.
    let (start, end) = (low.x + radius, (high.x - radius).max(low.x + radius));
    for (across, turn) in placed(count) {
        let first = lit.positions.len() as u32;
        let turned = Quat::from_rotation_y(turn);
        let shift = Vec3::new(-middle_x, 0.0, across * thick * 1.15);
        for ((point, normal), colour) in (shell.positions.iter())
            .zip(&shell.normals)
            .zip(&shell.colours)
        {
            let place = turned * (*point + shift);
            lit.positions.push(place.to_array());
            lit.normals.push((turned * *normal).to_array());
            lit.colours.push([colour.x, colour.y, colour.z, 1.0]);
            let on_line = Vec3::new(point.x.clamp(start, end), radius, 0.0);
            let outward = (*point - on_line).normalize_or(Vec3::Y);
            for_outline.normals.push((turned * outward).to_array());
        }
        lit.indices
            .extend(shell.indices.iter().map(|index| index + first));
    }
    lit.uvs = vec![[0.0, 0.0]; lit.positions.len()];
    for_outline.positions = lit.positions.clone();
    for_outline.uvs = lit.uvs.clone();
    for_outline.colours = lit.colours.clone();
    for_outline.indices = lit.indices.clone();
    (lit, for_outline)
}
