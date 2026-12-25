use bevy::ecs::system::RunSystemOnce;

use super::*;

/// Whether a model of two pieces is off screen, by whether each is shown
/// (not hidden) and drawn.
fn off_screen(pieces: [(bool, bool); 2]) -> bool {
    let mut world = World::new();
    let anchor = world.spawn_empty().id();
    for (shown, drawn) in pieces {
        let shown = match shown {
            true => InheritedVisibility::VISIBLE,
            false => InheritedVisibility::HIDDEN,
        };
        let drawn = match drawn {
            true => ViewVisibility::VISIBLE,
            false => ViewVisibility::HIDDEN,
        };
        let piece = world.spawn((Mesh3d::default(), ChildOf(anchor))).id();
        world.entity_mut(piece).insert((shown, drawn));
    }
    world
        .run_system_once(move |models: OffScreen| models.has(anchor))
        .unwrap()
}

#[test]
fn off_screen_is_when_nothing_draws_any_of_it() {
    assert!(off_screen([(true, false), (true, false)]));
    // Only its shadow falls in view.
    assert!(!off_screen([(true, false), (true, true)]));
}

#[test]
fn hidden_and_new_models_are_not_off_screen() {
    // It may be shown this frame.
    assert!(!off_screen([(false, false), (false, false)]));
    let mut world = World::new();
    let bare = world.spawn_empty().id();
    let has = world.run_system_once(move |models: OffScreen| models.has(bare));
    assert!(!has.unwrap());
}
