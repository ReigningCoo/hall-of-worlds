//! The ground in the menu of choices (`common::FabMenu`): the cell a menu
//! opened on the level is about (the one a left click would walk to), named
//! by its kind, and Walk here, which travels there.

use bevy::prelude::*;
use shared::dungeon::Cell;

use super::super::Shown;
use super::super::ground_hit::Ground;
use super::super::picking::pick;
use crate::common::{
    CurrentDungeon, DrawnGround, FabCategory, FabChosen, FabIcon, FabItem, FabMenu, FabSystems,
    FabThing, GameView, HallBend, fab_slot, words,
};
use crate::player::TravelTo;
use crate::view3d::ViewCamera;

const WALK: &str = "ground.walk";

/// The ground's part in the menu.
pub struct FabGroundPlugin;

impl Plugin for FabGroundPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (
                find_ground.in_set(FabSystems::Find),
                offer_walk.in_set(FabSystems::Answer),
                walk_there,
            ),
        );
    }
}

/// What a cell is called: "Grass", "Road".
fn cell_name(cell: Cell) -> String {
    words(&format!("{cell:?}"))
}

/// A menu just opened on the level: the cell there for every thing at the
/// point, and the ground walkable and named if it can be walked to.
fn find_ground(
    view: Res<State<GameView>>,
    mut menu: ResMut<FabMenu>,
    camera: Single<(&Camera, &GlobalTransform), With<ViewCamera>>,
    (dungeon, shown): (Res<CurrentDungeon>, Res<Shown>),
    (heights, bend): (Res<DrawnGround>, Res<HallBend>),
) {
    if *view.get() != GameView::Dungeon {
        return;
    }
    let Some(open) = menu.fresh_mut() else {
        return;
    };
    let Some(at) = open.things.first().map(|thing| thing.at) else {
        return;
    };
    let (camera, camera_transform) = *camera;
    let Ok(ray) = camera.viewport_to_world(camera_transform, at) else {
        return;
    };
    let ray = bend.unbend_ray(ray, super::super::CELL_SIZE, 0.0);
    let (level, seen) = (&dungeon.level, &dungeon.remembered);
    let Some((x, y)) = pick(ray, level, seen, &shown.solid_faces, Ground(Some(&heights))) else {
        return;
    };
    for thing in &mut open.things {
        thing.cell = Some((x, y));
        if thing.thing == FabThing::Ground {
            thing.name = cell_name(level.cell(x, y));
            thing.categories.add(FabCategory::Walkable);
            thing.categories.add(FabCategory::Named);
        }
    }
}

/// Walk here, on walkable ground.
fn offer_walk(mut menu: ResMut<FabMenu>) {
    let walkable = menu.target().is_some_and(|target| {
        target.thing == FabThing::Ground && target.has(FabCategory::Walkable)
    });
    if walkable {
        let icon = FabIcon::Icon("skoll/footsteps");
        menu.offer(FabItem::new(WALK, icon, "Walk here", fab_slot::WALK));
    }
}

/// Walk here travels to the cell.
fn walk_there(mut chosen: MessageReader<FabChosen>, mut travel: MessageWriter<TravelTo>) {
    for chosen in chosen.read().filter(|c| c.key == WALK) {
        if let Some((x, y)) = chosen.target.cell {
            travel.write(TravelTo { x, y });
        }
    }
}
