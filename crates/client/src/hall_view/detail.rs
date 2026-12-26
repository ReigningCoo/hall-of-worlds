//! Gates near the player are drawn with every moulding, those further off
//! plainly: the Hall has some 150 standing at once, most of them so far away
//! that a moulding is thinner than a pixel.

use bevy::prelude::*;
use shared::hall::GateDesign;

use super::GateModel;
use super::place::Gates;
use crate::common::MapPosition;
use crate::dungeon_map::CELL_SIZE;
use crate::player::Player;

/// How far from the player, in cells, gates are drawn with every moulding.
const NEAR: i64 = 14;

/// A design's frame, near and far, shared by every gate of it.
struct Frames {
    design: GateDesign,
    near: Handle<Mesh>,
    far: Handle<Mesh>,
}

/// The designs' frames made so far.
#[derive(Default)]
pub(super) struct FrameMeshes(Vec<Frames>);

impl FrameMeshes {
    /// A design's frame as seen from near or far, made when first asked for.
    pub(super) fn of(
        &mut self,
        design: GateDesign,
        near: bool,
        meshes: &mut Assets<Mesh>,
    ) -> Handle<Mesh> {
        let made = self.0.iter().position(|frames| frames.design == design);
        let i = made.unwrap_or_else(|| {
            self.0.push(Frames {
                design,
                near: meshes.add(GateModel::frame(design).mesh(CELL_SIZE)),
                far: meshes.add(GateModel::far_frame(design).mesh(CELL_SIZE)),
            });
            self.0.len() - 1
        });
        let frames = &self.0[i];
        if near { &frames.near } else { &frames.far }.clone()
    }
}

/// Gives each gate the frame for how far off it is, as the player walks or
/// other gates come to stand.
pub(super) fn detail_gates(
    player: Single<Ref<MapPosition>, With<Player>>,
    mut gates: ResMut<Gates>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut drawn: Query<&mut Mesh3d>,
) {
    if !player.is_changed() && !gates.is_changed() {
        return;
    }
    let (standing, frames) = gates.bypass_change_detection().frames();
    for ((x, y), design, frame) in standing {
        let near = (x - player.x).abs().max((y - player.y).abs()) <= NEAR;
        if let Ok(mut mesh) = drawn.get_mut(frame) {
            mesh.set_if_neq(Mesh3d(frames.of(design, near, &mut meshes)));
        }
    }
}
