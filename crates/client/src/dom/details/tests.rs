use bevy::ecs::system::RunSystemOnce;
use bevy::prelude::*;

use super::{DetailsParts, INDENT, closed_by, inner_indent};
use crate::dom::build::tests::{app, find};
use crate::dom::{Dom, Element, Template, UiEvent, UiValue, document};
use crate::html;
use crate::widgets::{ButtonPressed, ButtonState};

static ROWS: Template = html!(
    "rows",
    r#"<form id="t">
        <details id="a" name="g">
            <summary id="sa">A</summary>
            <details id="a1" indent="20">
                <summary id="sa1"><span id="box" gutter>9</span>A1</summary>
                <details id="a2"><summary id="sa2">A2</summary><p>In A2</p></details>
            </details>
        </details>
        <details id="b" name="g" open><summary id="sb">B</summary><p>In B</p></details>
        <details id="c"><summary id="sc">C</summary><p>In C</p></details>
        <details id="leaf" name="g"><summary id="sl">Leaf</summary></details>
    </form>"#
);

fn built() -> App {
    let mut app = app();
    app.world_mut().spawn(document(&ROWS));
    app.update();
    app
}

fn is_open(app: &mut App, id: &str) -> bool {
    let entity = find(app, id);
    app.world()
        .get::<Element>(entity)
        .unwrap()
        .attrs
        .has("open")
}

fn press(app: &mut App, summary: &str) {
    let summary = find(app, summary);
    app.world_mut().write_message(ButtonPressed(summary));
    app.update();
}

fn said(app: &mut App) -> Vec<(String, UiValue)> {
    let mut events = app.world_mut().resource_mut::<Messages<UiEvent>>();
    let said = events.drain();
    said.map(|event| (event.id.to_string(), event.value))
        .collect()
}

fn body_shows(app: &mut App, id: &str) -> bool {
    let entity = find(app, id);
    let parts = *app.world().get::<DetailsParts>(entity).unwrap();
    app.world().get::<Node>(parts.body).unwrap().display != Display::None
}

#[test]
fn the_rows_are_good_markup() {
    ROWS.assert_good();
}

#[test]
fn opening_one_closes_its_open_namesakes_beside_it() {
    let mut app = built();
    assert!(is_open(&mut app, "t/b") && body_shows(&mut app, "t/b"));
    said(&mut app);
    press(&mut app, "t/sa");
    assert!(is_open(&mut app, "t/a") && body_shows(&mut app, "t/a"));
    assert!(!is_open(&mut app, "t/b") && !body_shows(&mut app, "t/b"));
    let told = said(&mut app);
    assert!(told.contains(&("t/a".into(), UiValue::Flag(true))));
    assert!(told.contains(&("t/b".into(), UiValue::Flag(false))));
    // One with no name is left alone, and closes again on a second press.
    press(&mut app, "t/sc");
    assert!(is_open(&mut app, "t/a") && is_open(&mut app, "t/c"));
    press(&mut app, "t/sc");
    assert!(!is_open(&mut app, "t/c"));
}

#[test]
fn a_details_with_nothing_inside_never_opens() {
    let mut app = built();
    press(&mut app, "t/sl");
    assert!(!is_open(&mut app, "t/leaf"));
    let leaf = find(&mut app, "t/leaf");
    assert!(
        app.world()
            .get::<DetailsParts>(leaf)
            .unwrap()
            .chevron
            .is_none()
    );
}

#[test]
fn code_opens_one_through_dom() {
    let mut app = built();
    app.world_mut()
        .run_system_once(|mut dom: Dom| dom.set_flag("t/c", "open", true))
        .unwrap();
    app.update();
    assert!(body_shows(&mut app, "t/c"));
}

#[test]
fn deeper_rows_go_further_in_after_the_gutter() {
    let mut app = built();
    // In `a`: one level in. Its gutter's column (holding its box) comes
    // first, then the indent, then the raised box, which looks like a button.
    let summary = find(&mut app, "t/sa1");
    let children: Vec<Entity> = app.world().get::<Children>(summary).unwrap().to_vec();
    let boxed = find(&mut app, "t/box");
    let boxed = app.world().get::<ChildOf>(boxed).unwrap();
    assert_eq!(boxed.parent(), children[0]);
    let room = app.world().get::<Node>(children[1]).unwrap().width;
    assert_eq!(room, px(INDENT));
    assert!(app.world().get::<ButtonState>(children[2]).is_some());
    assert!(app.world().get::<ButtonState>(summary).is_none());
    // In `a1`, whose rows go 20 further.
    let summary = find(&mut app, "t/sa2");
    let first = app.world().get::<Children>(summary).unwrap()[0];
    assert_eq!(
        app.world().get::<Node>(first).unwrap().width,
        px(INDENT + 20.0)
    );
}

#[test]
fn indents_add_up_by_nesting() {
    assert_eq!(inner_indent(0.0, None), INDENT);
    assert_eq!(inner_indent(INDENT, Some(20.0)), INDENT + 20.0);
}

#[test]
fn only_open_namesakes_close() {
    let (one, two, three, four) = (
        Entity::from_raw_u32(1).unwrap(),
        Entity::from_raw_u32(2).unwrap(),
        Entity::from_raw_u32(3).unwrap(),
        Entity::from_raw_u32(4).unwrap(),
    );
    let beside = [
        (one, Some("g"), true),
        (two, Some("g"), true),
        (three, Some("h"), true),
        (four, Some("g"), false),
    ];
    assert_eq!(closed_by(one, Some("g"), beside), vec![two]);
    assert!(closed_by(one, None, beside).is_empty());
}
