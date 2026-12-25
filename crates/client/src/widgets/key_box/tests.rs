use super::capture::Outcome;
use super::show::words;
use super::*;
use crate::common::Mods;

fn waiting() -> KeyWaiting {
    let mut waiting = KeyWaiting::default();
    waiting.start(Entity::PLACEHOLDER, Mods::NONE);
    waiting
}

fn chosen(key: KeyCode, mods: Mods) -> Option<Outcome> {
    Some(Outcome::Chosen(Some(Binding::new(key, mods))))
}

#[test]
fn a_key_is_taken_at_once() {
    assert_eq!(
        waiting().step(KeyCode::KeyG, true),
        chosen(KeyCode::KeyG, Mods::NONE)
    );
}

#[test]
fn a_key_with_a_modifier_held_is_that_combination() {
    let mut waiting = waiting();
    assert_eq!(waiting.step(KeyCode::ShiftRight, true), None);
    assert_eq!(
        waiting.step(KeyCode::KeyG, true),
        chosen(KeyCode::KeyG, Mods::SHIFT)
    );
}

#[test]
fn a_modifier_let_go_alone_is_itself() {
    let mut waiting = waiting();
    waiting.step(KeyCode::ControlLeft, true);
    waiting.step(KeyCode::ShiftLeft, true);
    assert_eq!(
        waiting.step(KeyCode::ShiftLeft, false),
        chosen(KeyCode::ShiftLeft, Mods::CTRL)
    );
}

#[test]
fn letting_go_of_an_earlier_modifier_binds_nothing() {
    let mut waiting = waiting();
    waiting.step(KeyCode::ControlLeft, true);
    waiting.step(KeyCode::ShiftLeft, true);
    assert_eq!(waiting.step(KeyCode::ControlLeft, false), None);
}

#[test]
fn escape_cancels_and_backspace_empties() {
    let mut held = waiting();
    held.step(KeyCode::ShiftLeft, true);
    assert_eq!(held.step(KeyCode::Escape, true), Some(Outcome::Cancelled));
    assert_eq!(
        waiting().step(KeyCode::Backspace, true),
        Some(Outcome::Chosen(None))
    );
}

#[test]
fn a_box_says_what_it_waits_for() {
    let key_box = KeyBox {
        binding: Some(Binding::new(KeyCode::KeyG, Mods::SHIFT)),
        warned: false,
    };
    assert_eq!(words(&key_box, None), "Shift + G");
    let mut waiting = waiting();
    assert_eq!(words(&key_box, Some(&waiting)), "Press key");
    waiting.step(KeyCode::ShiftLeft, true);
    assert_eq!(words(&key_box, Some(&waiting)), "Shift + …");
    assert_eq!(words(&KeyBox::default(), None), "");
}

#[test]
fn going_to_another_window_binds_nothing() {
    use bevy::ecs::system::RunSystemOnce;
    use bevy::input::ButtonState as KeyState;
    use bevy::input::keyboard::{Key, KeyboardFocusLost, KeyboardInput};

    let mut world = World::new();
    world.init_resource::<super::super::text_box::PressedThisFrame>();
    world.init_resource::<super::super::TextFocus>();
    world.init_resource::<ButtonInput<KeyCode>>();
    world.init_resource::<Messages<super::super::ButtonPressed>>();
    world.init_resource::<Messages<KeyboardInput>>();
    world.init_resource::<Messages<KeyboardFocusLost>>();
    world.init_resource::<Messages<KeyChosen>>();
    let key_box = world
        .spawn((KeyBox::default(), super::super::ButtonState::Normal))
        .id();
    let mut waiting = KeyWaiting::default();
    waiting.start(key_box, Mods::NONE);
    waiting.step(KeyCode::AltLeft, true);
    world.insert_resource(waiting);
    // Alt+Tab: Alt is let go of as the window loses the keyboard.
    world.write_message(KeyboardInput {
        key_code: KeyCode::AltLeft,
        logical_key: Key::Alt,
        state: KeyState::Released,
        text: None,
        repeat: false,
        window: Entity::PLACEHOLDER,
    });
    world.write_message(KeyboardFocusLost);
    world.run_system_once(take_keys).unwrap();
    assert!(world.resource::<KeyWaiting>().entity.is_none());
    assert!(world.resource::<Messages<KeyChosen>>().is_empty());
}
