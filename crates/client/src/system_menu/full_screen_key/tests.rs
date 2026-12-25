use bevy::ecs::system::RunSystemOnce;
use bevy::input::keyboard::Key;

use super::*;
use crate::common::DisplayChoice;

/// Whether Alt+Enter changes how the window is shown, with a key box
/// `waiting` or not.
fn toggles(waiting: KeyWaiting) -> bool {
    let mut world = World::new();
    world.init_resource::<Messages<KeyboardInput>>();
    world.init_resource::<Messages<KeyboardFocusLost>>();
    world.init_resource::<ButtonInput<KeyCode>>();
    world.init_resource::<TextFocus>();
    world.init_resource::<Preferences>();
    world.insert_resource(SystemMenu::Settings);
    world.insert_resource(RememberWindow(false));
    world.insert_resource(DisplayInUse(DisplayChoice::default()));
    world.insert_resource(waiting);
    let keys = [(KeyCode::AltLeft, Key::Alt), (KeyCode::Enter, Key::Enter)];
    for (key_code, logical_key) in keys {
        world.write_message(KeyboardInput {
            key_code,
            logical_key,
            state: ButtonState::Pressed,
            text: None,
            repeat: false,
            window: Entity::PLACEHOLDER,
        });
    }
    world.run_system_once(toggle_full_screen).unwrap();
    *world.resource::<DisplayInUse>() != DisplayInUse(DisplayChoice::default())
}

#[test]
fn full_screens_keys_only_fill_a_key_box_that_waits_for_them() {
    assert!(toggles(KeyWaiting::default()));
    assert!(!toggles(KeyWaiting::for_test()));
}
