use bevy::ecs::system::RunSystemOnce;
use bevy::input::mouse::AccumulatedMouseScroll;

use super::*;
use crate::common::TouchGesture;

#[test]
fn the_requesters_are_good_markup() {
    KILLED.assert_good();
}

fn test_app(shown: Option<&'static str>) -> App {
    let mut app = App::new();
    app.init_resource::<ButtonInput<KeyCode>>()
        .init_resource::<ButtonInput<MouseButton>>()
        .init_resource::<AccumulatedMouseScroll>()
        .init_resource::<TouchGesture>()
        .insert_resource(Killed {
            shown,
            ok_by_key: false,
        });
    app
}

fn press_everything(app: &mut App) {
    let world = app.world_mut();
    let mut keys = world.resource_mut::<ButtonInput<KeyCode>>();
    keys.press(KeyCode::KeyM);
    keys.press(KeyCode::Enter);
    world
        .resource_mut::<ButtonInput<MouseButton>>()
        .press(MouseButton::Right);
    world.resource_mut::<AccumulatedMouseScroll>().delta = Vec2::Y;
    world.resource_mut::<TouchGesture>().pinch = 2.0;
    world.run_system_once(take_input).unwrap();
}

#[test]
fn while_shown_nothing_reaches_the_game_and_enter_is_its_ok() {
    let mut app = test_app(Some("killed"));
    press_everything(&mut app);
    let world = app.world();
    assert!(
        !world
            .resource::<ButtonInput<KeyCode>>()
            .pressed(KeyCode::KeyM)
    );
    let mouse = world.resource::<ButtonInput<MouseButton>>();
    assert!(!mouse.pressed(MouseButton::Right));
    assert_eq!(world.resource::<AccumulatedMouseScroll>().delta, Vec2::ZERO);
    assert_eq!(world.resource::<TouchGesture>().pinch, 1.0);
    assert!(world.resource::<Killed>().ok_by_key);
}

#[test]
fn closed_it_takes_nothing() {
    let mut app = test_app(None);
    press_everything(&mut app);
    let world = app.world();
    assert!(
        world
            .resource::<ButtonInput<KeyCode>>()
            .pressed(KeyCode::KeyM)
    );
    let mouse = world.resource::<ButtonInput<MouseButton>>();
    assert!(mouse.pressed(MouseButton::Right));
    assert!(!world.resource::<Killed>().ok_by_key);
}
