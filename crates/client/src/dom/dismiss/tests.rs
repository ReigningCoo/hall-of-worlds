use bevy::ecs::system::RunSystemOnce;
use bevy::prelude::*;

use super::dismiss_by_escape;
use crate::dom::build::tests::{app, find};
use crate::dom::{Template, UiEvent, UiValue, document};
use crate::html;

static QUESTIONS: Template = html!(
    "questions",
    r#"<form id="q">
        <dialog id="ask" title="A question" depth="0"><p>Sure?</p></dialog>
        <dialog id="over" title="Another" depth="1"><p>Really?</p></dialog>
        <dialog id="told" title="Told" depth="2" stays><p>Read this.</p></dialog>
        <dialog id="menu" title="The menu's" depth="11"><p>Quit?</p></dialog>
    </form>"#
);

/// Presses Esc with only these on show: what was said, and whether the key is left.
fn esc_with(shown: &[&str]) -> (Vec<String>, bool) {
    let mut app = app();
    app.init_resource::<ButtonInput<KeyCode>>();
    app.world_mut().spawn(document(&QUESTIONS));
    app.update();
    for id in ["q/ask", "q/over", "q/told", "q/menu"] {
        let layer = find(&mut app, id);
        let seen = match shown.contains(&id) {
            true => InheritedVisibility::VISIBLE,
            false => InheritedVisibility::HIDDEN,
        };
        app.world_mut().entity_mut(layer).insert(seen);
    }
    let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
    keys.press(KeyCode::Escape);
    app.world_mut().run_system_once(dismiss_by_escape).unwrap();
    let keys = app.world().resource::<ButtonInput<KeyCode>>();
    let left = keys.just_pressed(KeyCode::Escape);
    app.update();
    let mut events = app.world_mut().resource_mut::<Messages<UiEvent>>();
    let said = events.drain().map(|event| {
        assert_eq!(event.value, UiValue::Dismissed);
        event.id.to_string()
    });
    (said.collect(), left)
}

#[test]
fn esc_dismisses_the_question_in_front() {
    assert_eq!(esc_with(&["q/ask"]), (vec!["q/ask".to_owned()], false));
    let both = esc_with(&["q/ask", "q/over"]);
    assert_eq!(both, (vec!["q/over".to_owned()], false));
}

#[test]
fn esc_is_left_with_no_question_to_close() {
    assert_eq!(esc_with(&[]), (vec![], true));
    // One that stays, and what it covers.
    assert_eq!(esc_with(&["q/ask", "q/told"]), (vec![], true));
    // The menus close their own.
    assert_eq!(esc_with(&["q/ask", "q/menu"]), (vec![], true));
}
