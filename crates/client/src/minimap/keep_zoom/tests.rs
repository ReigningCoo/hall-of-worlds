use bevy::ecs::system::RunSystemOnce;
use bevy::prelude::*;

use super::keep_zoom;
use crate::common::GameView;
use crate::minimap::{FullMap, MAX_ZOOM, MIN_ZOOM, OPENING_ZOOM};

fn app(view: GameView) -> App {
    let mut app = App::new();
    app.insert_resource(State::new(view))
        .init_resource::<FullMap>();
    app
}

fn step(app: &mut App) {
    app.world_mut()
        .run_system_once(keep_zoom)
        .expect("the system runs");
}

fn set_open(app: &mut App, open: bool) {
    app.world_mut().resource_mut::<FullMap>().set_open(open);
    step(app);
}

fn zoom(app: &App) -> f32 {
    app.world().resource::<FullMap>().zoom
}

fn zoom_to(app: &mut App, to: f32) {
    app.world_mut().resource_mut::<FullMap>().zoom = to;
    step(app);
}

fn view(app: &mut App, to: GameView) {
    app.insert_resource(State::new(to));
    step(app);
}

#[test]
fn it_first_opens_at_twice_the_minimaps_scale() {
    let mut app = app(GameView::Dungeon);
    step(&mut app);
    set_open(&mut app, true);
    assert_eq!(zoom(&app), OPENING_ZOOM);
}

#[test]
fn it_opens_again_at_the_zoom_it_was_closed_at() {
    let mut app = app(GameView::Dungeon);
    step(&mut app);
    set_open(&mut app, true);
    zoom_to(&mut app, MAX_ZOOM);
    set_open(&mut app, false);
    set_open(&mut app, true);
    assert_eq!(zoom(&app), MAX_ZOOM);
    // The centre still starts on the player.
    assert_eq!(app.world().resource::<FullMap>().centre, None);
}

#[test]
fn world_and_grid_maps_keep_their_own_zooms() {
    let mut app = app(GameView::Dungeon);
    step(&mut app);
    set_open(&mut app, true);
    zoom_to(&mut app, MAX_ZOOM);
    set_open(&mut app, false);

    view(&mut app, GameView::WorldMap);
    set_open(&mut app, true);
    assert_eq!(zoom(&app), OPENING_ZOOM);
    zoom_to(&mut app, MIN_ZOOM);
    // Changing view while it is open takes that kind's zoom.
    view(&mut app, GameView::Dungeon);
    assert_eq!(zoom(&app), MAX_ZOOM);
    set_open(&mut app, false);

    view(&mut app, GameView::WorldMap);
    set_open(&mut app, true);
    assert_eq!(zoom(&app), MIN_ZOOM);
}
