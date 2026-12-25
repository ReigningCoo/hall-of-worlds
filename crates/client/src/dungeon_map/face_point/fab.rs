//! The level in the menu of choices (`common::FabMenu`): the cell a menu
//! opened on the level is about (the one a left click would walk to), the
//! ground named by its kind and what it is for, and Walk here, which travels
//! there; what else is at the point (`place.rs`), Go and Pick (`way.rs`), and
//! the outline round what the menu is about (`outline.rs`).

use bevy::prelude::*;
use shared::dungeon::Cell;

use super::super::Shown;
use super::super::ground_hit::Ground;
use super::super::picking::{door_under, pick};
use super::place::{Found, ground_categories, place_at};
use crate::common::{
    CurrentDungeon, DoorSigns, DrawnGround, FabCategory, FabChosen, FabIcon, FabItem, FabMenu,
    FabOpen, FabPart, FabSystems, FabTarget, FabThing, GameView, HallBend, fab_slot, words,
};
use crate::player::TravelTo;
use crate::traps::KnownTraps;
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
                (offer_walk, super::way::offer_go, super::way::offer_pick)
                    .in_set(FabSystems::Answer),
                (walk_there, super::way::go_there),
                super::outline::outline_fab_target
                    .after(FabSystems::Show)
                    .run_if(in_state(GameView::Dungeon)),
            ),
        );
    }
}

/// What a cell is called: "Grass", "Road".
fn cell_name(cell: Cell) -> String {
    words(&format!("{cell:?}"))
}

/// A menu just opened on the level: the cell there for every thing at the
/// point, the ground named with what it is for (walking, water, a fire),
/// and what else is there (`place.rs`) on the place the hover box named.
fn find_ground(
    view: Res<State<GameView>>,
    mut menu: ResMut<FabMenu>,
    camera: Single<(&Camera, &GlobalTransform), With<ViewCamera>>,
    (dungeon, shown, known): (Res<CurrentDungeon>, Res<Shown>, Res<KnownTraps>),
    (heights, bend, signs): (Res<DrawnGround>, Res<HallBend>, Res<DoorSigns>),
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
    let (walls, ground) = (&shown.solid_faces, Ground(Some(&heights)));
    // At a door or the sign over it, the ground is that in front of the
    // door, not what is behind them.
    let door = door_under(ray, &signs, &dungeon.buildings, walls, ground);
    let front = door.and_then(|id| {
        let building = dungeon.buildings.iter().find(|b| b.id == id)?;
        let ((x, y), (dx, dy)) = (building.door, building.faces);
        Some((x + dx, y + dy))
    });
    // None where a wall is behind what stands there, high on it.
    let cell = front.or_else(|| pick(ray, level, seen, walls, ground));
    let found = place_at(ray, (&dungeon, &shown, &known), ground, (door, cell));
    for thing in &mut open.things {
        thing.cell = cell;
        if let Some((x, y)) = cell.filter(|_| thing.thing == FabThing::Ground) {
            let categories = ground_categories(level, (x, y));
            thing.name = match categories.has(FabCategory::Fire) {
                true => "Campfire".to_owned(),
                false => cell_name(level.cell(x, y)),
            };
            thing.categories = categories;
            thing.categories.add(FabCategory::Named);
        }
    }
    add_place(open, found);
}

/// What was found goes on the place the hover box named (or a token, for a
/// Hall gate drawn as one), or on a place of its own before the ground.
fn add_place(open: &mut FabOpen, found: Found) {
    if found.categories.is_empty() {
        return;
    }
    let gate = found.part == FabPart::Gate;
    let on = |t: &FabTarget| match t.thing {
        FabThing::Place => true,
        FabThing::Token(_) => gate,
        _ => false,
    };
    let index = match open.things.iter().position(on) {
        Some(index) => index,
        None => {
            let at = open.things.first().map_or(Vec2::ZERO, |t| t.at);
            let name = found.name.unwrap_or("Here");
            let mut place = FabTarget::new(FabThing::Place, name, at);
            place.categories.add(FabCategory::Named);
            let ground = (open.things.iter()).position(|t| t.thing == FabThing::Ground);
            let index = ground.unwrap_or(open.things.len());
            open.things.insert(index, place);
            index
        }
    };
    let place = &mut open.things[index];
    place.cell = found.cell.or(place.cell);
    place.part = found.part;
    for category in found.categories.iter() {
        place.categories.add(category);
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
