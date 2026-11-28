use bevy::prelude::*;

use super::{BuildAtOnce, Pace, StartupDocumentsLater};
use crate::dom::{Dom, Element, Template, document, test_app};
use crate::html;
use crate::widgets::UiId;

static FIRST: Template = html!("first", r#"<form id="first"><p id="words">Now</p></form>"#);
static SECOND: Template = html!(
    "second",
    r#"<form id="second"><p id="words">Later</p></form>"#
);

fn has(app: &mut App, id: &str) -> Option<Entity> {
    let world = app.world_mut();
    let mut ids = world.query_filtered::<(Entity, &UiId), With<Element>>();
    let found = ids.iter(world).find(|(_, known)| known.to_string() == id);
    found.map(|(entity, _)| entity)
}

fn hidden(app: &App, entity: Entity) -> bool {
    app.world().get::<Node>(entity).unwrap().display == Display::None
}

#[test]
fn startup_documents_wait_and_changes_to_them_wait_too() {
    let mut app = test_app();
    app.insert_resource(StartupDocumentsLater(true))
        .add_systems(Startup, |mut commands: Commands| {
            commands.spawn((document(&FIRST), BuildAtOnce));
            commands.spawn(document(&SECOND));
        })
        // Asked in the first frame, before the second is built.
        .add_systems(Update, |mut dom: Dom, mut asked: Local<bool>| {
            if !std::mem::replace(&mut *asked, true) {
                dom.set_flag("second/words", "hidden", true);
            }
        });
    app.update();
    assert!(has(&mut app, "first/words").is_some());
    assert!(has(&mut app, "second/words").is_none());
    app.update();
    let words = has(&mut app, "second/words").expect("built in the next frame");
    assert!(hidden(&app, words));
}

#[test]
fn quick_frames_build_more_and_slow_ones_fewer() {
    assert_eq!(Pace::after(1, 0.01), 2);
    assert_eq!(Pace::after(16, 0.01), 16);
    assert_eq!(Pace::after(4, 0.05), 4);
    assert_eq!(Pace::after(4, 0.2), 2);
    assert_eq!(Pace::after(1, 0.2), 1);
}
