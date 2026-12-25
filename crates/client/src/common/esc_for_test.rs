//! For tests of what takes Esc before the system menu: the key pressed as the
//! keyboard presses it, and whether the menu would still have seen it.

use bevy::ecs::schedule::{LogLevel, ScheduleBuildSettings};
use bevy::input::keyboard::{Key, KeyboardFocusLost, KeyboardInput, keyboard_input_system};
use bevy::input::{ButtonState, InputSystems};
use bevy::prelude::*;

use crate::dom::DomInput;

/// Whether Esc was still there for the system menu.
#[derive(Resource, Default)]
struct MenuSaw(bool);

/// Presses Esc and runs one frame of an app that `set_up` gave its systems;
/// answers the app, and whether Esc reached the system menu.
///
/// Bevy runs systems that use the same things in any order unless told, and
/// may choose the right one here but not in the game. So that is an error here:
/// a system must say it runs after the keys are read and before the menu.
pub fn press_esc(set_up: impl FnOnce(&mut App)) -> (App, bool) {
    let mut app = App::new();
    set_up(&mut app);
    app.init_resource::<ButtonInput<KeyCode>>()
        .init_resource::<ButtonInput<Key>>()
        .add_message::<KeyboardInput>()
        .add_message::<KeyboardFocusLost>()
        .init_resource::<MenuSaw>()
        .configure_sets(PreUpdate, DomInput::Front.after(InputSystems))
        .add_systems(
            PreUpdate,
            (
                keyboard_input_system.in_set(InputSystems),
                look.in_set(DomInput::Front),
            ),
        )
        .edit_schedule(PreUpdate, |schedule| {
            schedule.set_build_settings(ScheduleBuildSettings {
                ambiguity_detection: LogLevel::Error,
                ..default()
            });
        });
    app.world_mut().write_message(KeyboardInput {
        key_code: KeyCode::Escape,
        logical_key: Key::Escape,
        state: ButtonState::Pressed,
        text: None,
        repeat: false,
        window: Entity::PLACEHOLDER,
    });
    app.update();
    let saw = app.world().resource::<MenuSaw>().0;
    (app, saw)
}

fn look(keys: Res<ButtonInput<KeyCode>>, mut saw: ResMut<MenuSaw>) {
    saw.0 = keys.just_pressed(KeyCode::Escape);
}
