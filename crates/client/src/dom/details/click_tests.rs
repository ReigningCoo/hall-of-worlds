//! Clicks on accordions in two documents at once (as the Skills tab and the
//! debug menu's Learn Skills are): each list opens and closes its own rows,
//! however the clicks go between them.

use bevy::prelude::*;

use super::DetailsParts;
use crate::dom::Click;
use crate::dom::build::tests::{app, find};
use crate::dom::{Element, Template, document};
use crate::html;

static ONE: Template = html!(
    "one",
    r#"<form id="one">
        <details id="a" name="g"><summary id="sa">A</summary><p>In A</p></details>
        <details id="b" name="g"><summary id="sb">B</summary><p>In B</p></details>
    </form>"#
);

static TWO: Template = html!(
    "two",
    r#"<form id="two">
        <details id="a" name="g">
            <summary id="sa"><input id="box" type="checkbox" gutter/>A</summary><p>In A</p>
        </details>
    </form>"#
);

fn is_open(app: &mut App, id: &str) -> bool {
    let entity = find(app, id);
    let open = app
        .world()
        .get::<Element>(entity)
        .unwrap()
        .attrs
        .has("open");
    let parts = *app.world().get::<DetailsParts>(entity).unwrap();
    let shows = app.world().get::<Node>(parts.body).unwrap().display != Display::None;
    assert_eq!(
        open, shows,
        "{id} is open but its body is not shown, or not"
    );
    open
}

/// A click on the summary's raised box (where the pointer finds it), passed
/// up to the summary as the input systems pass it.
fn click(app: &mut App, summary: &str) {
    let summary = find(app, summary);
    let raised = *app
        .world()
        .get::<Children>(summary)
        .unwrap()
        .last()
        .unwrap();
    let at = Vec2::ZERO;
    app.world_mut().trigger(Click {
        entity: raised,
        at,
        count: 1,
    });
    app.update();
}

#[test]
fn the_markup_is_good() {
    ONE.assert_good();
    TWO.assert_good();
}

#[test]
fn rows_in_two_documents_each_open_and_close() {
    let mut app = app();
    app.world_mut().spawn(document(&ONE));
    app.update();
    click(&mut app, "one/sa");
    assert!(is_open(&mut app, "one/a"));
    // The second list comes after the first has been used.
    app.world_mut().spawn(document(&TWO));
    app.update();
    click(&mut app, "two/sa");
    assert!(is_open(&mut app, "two/a") && is_open(&mut app, "one/a"));
    click(&mut app, "one/sa");
    assert!(!is_open(&mut app, "one/a") && is_open(&mut app, "two/a"));
    click(&mut app, "one/sb");
    assert!(is_open(&mut app, "one/b"));
    click(&mut app, "two/sa");
    assert!(!is_open(&mut app, "two/a") && is_open(&mut app, "one/b"));
}

#[test]
fn a_click_on_a_gutter_control_leaves_its_row() {
    let mut app = app();
    app.world_mut().spawn(document(&TWO));
    app.update();
    let boxed = find(&mut app, "two/box");
    app.world_mut().trigger(Click {
        entity: boxed,
        at: Vec2::ZERO,
        count: 1,
    });
    app.update();
    assert!(!is_open(&mut app, "two/a"));
}
