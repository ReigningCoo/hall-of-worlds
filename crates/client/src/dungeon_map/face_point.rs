//! A place pointed at on the map (`common::PointedAtMap`: where the menu of
//! choices opened) turns the player towards the ground there
//! (`common::FaceTowards`); the ground's own part in that menu is `fab`.

mod fab;
mod outline;
mod place;
mod way;

use bevy::prelude::*;

use super::CELL_SIZE;
use super::ground_hit::Ground;
use crate::common::{DrawnGround, FaceTowards, GameView, HallBend, PointedAtMap};
use crate::view3d::ViewCamera;

pub(super) use fab::FabGroundPlugin as Fab;

pub(super) fn face_pointed_at(
    view: Res<State<GameView>>,
    mut pointed: MessageReader<PointedAtMap>,
    camera: Single<(&Camera, &GlobalTransform), With<ViewCamera>>,
    (heights, bend): (Res<DrawnGround>, Res<HallBend>),
    mut face: MessageWriter<FaceTowards>,
) {
    let (camera, camera_transform) = *camera;
    for PointedAtMap(at) in pointed.read() {
        if *view.get() != GameView::Dungeon {
            continue;
        }
        let Ok(ray) = camera.viewport_to_world(camera_transform, *at) else {
            continue;
        };
        let ray = bend.unbend_ray(ray, CELL_SIZE, 0.0);
        let ground = Ground(Some(&heights));
        if let Some((_, point, _)) = ground.hit(ray) {
            face.write(FaceTowards(super::spot_of(ground.origin(), point)));
        }
    }
}
