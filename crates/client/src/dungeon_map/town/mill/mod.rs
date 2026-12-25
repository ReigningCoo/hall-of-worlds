//! A miller's mill (owner, 2026-11-18; made smaller 2026-12-19): over its
//! round tower, a cone of a roof far taller than other roofs, with a black
//! outline; before it, an X of four canvas sails turning round a hub, of
//! which only the part passing low is drawn, so the rest of the windmill is
//! only suggested (`sails.rs`, turned by `turning.rs`). Looks only: it blocks
//! nothing.

use bevy::prelude::*;
use shared::site::BuildingLook;

use super::super::mesh::RAISED_NORMAL;
use super::super::outlined::{OUTLINE_WIDTH, add_face, grown_face};
use super::super::walls::{Layer, Layers, Scene};
use super::super::{CELL_SIZE, WALL_HEIGHT};
use super::{ROOF_RISE, WALL_OUT, emit, layer_colour, roof_paint};
use crate::common::DrawOrigin;

mod bar;
mod sails;
mod turning;

pub(in crate::dungeon_map) use sails::MillSails;
pub(in crate::dungeon_map) use turning::TurningSailsPlugin;

/// How far the roof rises above the walls, and how far its eaves reach past
/// them.
pub(super) const MILL_ROOF_RISE: f32 = CELL_SIZE * 5.0;
const EAVES: f32 = CELL_SIZE * 0.2;

/// Pieces round the cone and up it, each about a cell, so each takes one
/// whole tile of the picture.
const AROUND: usize = 24;
const UP: usize = 5;

/// The light on the cone comes from above and the south east a little, so
/// its round shows.
const LIT_FROM: Vec3 = Vec3::new(0.3, 1.0, 0.5);

/// The middle of a mill at the foot of its walls, and its walls' reach from
/// it.
fn middle_and_reach(building: &BuildingLook, origin: DrawOrigin) -> (Vec3, f32) {
    let x0 = building.rects.iter().map(|r| r.x).min().unwrap_or(0);
    let y0 = building.rects.iter().map(|r| r.y).min().unwrap_or(0);
    let x1 = building
        .rects
        .iter()
        .map(|r| r.x + r.width)
        .max()
        .unwrap_or(1);
    let y1 = building
        .rects
        .iter()
        .map(|r| r.y + r.height)
        .max()
        .unwrap_or(1);
    let corner = origin.cell(x0, y0);
    let across = Vec2::new((x1 - x0 - 1) as f32, (y1 - y0 - 1) as f32) / 2.0;
    let middle = Vec3::new(corner.x + across.x, 0.0, corner.y + across.y) * CELL_SIZE;
    let half_cells = ((x1 - x0).min(y1 - y0) - 1) as f32 / 2.0;
    (middle, half_cells * CELL_SIZE + WALL_OUT)
}

/// A cone's `normal` leaning back just enough to count as a top
/// (`RAISED_NORMAL`), which the edge of sight doesn't cut: on a mill as narrow
/// as these the cone is too steep to. Still facing mostly out, so its picture
/// keeps to its slope.
fn as_top(normal: Vec3) -> Vec3 {
    let up = RAISED_NORMAL + 0.05;
    if normal.y >= up {
        return normal;
    }
    let out = Vec3::new(normal.x, 0.0, normal.z).normalize_or_zero();
    out * (1.0 - up * up).sqrt() + Vec3::Y * up
}

/// The mill's roof and sails, over the building drawn as usual.
pub(super) fn build_mill(
    layers: &mut Layers,
    scene: &Scene,
    building: &BuildingLook,
    layer: Layer,
) {
    let (middle, reach) = middle_and_reach(building, scene.origin);
    let radius = reach + EAVES;
    // Its foot a little below the plain roof's top, which it hides.
    let foot = WALL_HEIGHT + ROOF_RISE * 0.25;
    let point = |turn: usize, up: usize| {
        let angle = turn as f32 / AROUND as f32 * std::f32::consts::TAU;
        let share = up as f32 / UP as f32;
        let out = radius * (1.0 - share);
        middle
            + Vec3::new(
                angle.cos() * out,
                foot + MILL_ROOF_RISE * share,
                angle.sin() * out,
            )
    };
    let paint = roof_paint(building.roof);
    let shade = layer_colour(layer);
    for turn in 0..AROUND {
        for up in 0..UP {
            let corners = [
                point(turn, up),
                point(turn + 1, up),
                point(turn + 1, up + 1),
                point(turn, up + 1),
            ];
            let normal = (corners[1] - corners[0])
                .cross(corners[3] - corners[0])
                .normalize_or_zero();
            let centre = corners.iter().copied().sum::<Vec3>() / 4.0;
            let normal = if normal.dot(centre - middle) < 0.0 {
                -normal
            } else {
                normal
            };
            let lit = 0.7 + 0.3 * normal.dot(LIT_FROM.normalize()).max(0.0);
            let uvs = paint.corners([(0.0, 1.0), (1.0, 1.0), (1.0, 0.0), (0.0, 0.0)]);
            let top = as_top(normal);
            emit(layers, scene, layer, corners, top, uvs, [shade * lit; 4]);
            if layer != Layer::SeeThrough {
                let hull = grown_face(corners, normal, OUTLINE_WIDTH);
                add_face(&mut layers.outlined.black, hull, normal);
            }
        }
    }
    sails::build_sails(layers, scene, building, layer, (middle, radius));
}
