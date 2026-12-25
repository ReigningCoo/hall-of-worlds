use bevy::prelude::*;

use super::{KnownIds, find};
use crate::dom::parts::ControlOf;
use crate::widgets::UiId;

/// A world where a widget's id leads to `element`.
fn world() -> (App, Entity, Entity) {
    let mut app = App::new();
    super::add(&mut app);
    let element = app.world_mut().spawn_empty().id();
    let id = UiId::new("form", "row").at(2);
    let widget = app.world_mut().spawn((id, ControlOf(element))).id();
    (app, element, widget)
}

#[test]
fn an_id_is_found_as_written_and_leads_to_the_controls_element() {
    let (app, element, _) = world();
    assert_eq!(find(app.world(), "form/row.2"), Some(element));
    assert_eq!(find(app.world(), "form/row"), None);
}

#[test]
fn ids_replaced_or_gone_are_forgotten() {
    let (mut app, element, widget) = world();
    app.world_mut()
        .entity_mut(widget)
        .insert(UiId::new("form", "other"));
    assert_eq!(find(app.world(), "form/row.2"), None);
    assert_eq!(find(app.world(), "form/other"), Some(element));
    app.world_mut().despawn(widget);
    assert_eq!(find(app.world(), "form/other"), None);
    assert!(app.world().resource::<KnownIds>().0.is_empty());
}

#[test]
fn an_id_on_something_that_is_no_element_is_not_found() {
    let (mut app, ..) = world();
    app.world_mut().spawn(UiId::new("form", "plain"));
    assert_eq!(find(app.world(), "form/plain"), None);
}
