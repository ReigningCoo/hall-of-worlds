use super::*;
use crate::widgets::UiId;

fn app() -> App {
    let mut app = App::new();
    app.add_message::<UiEvent>()
        .add_message::<FullMapClick>()
        .add_message::<ToServer>()
        .add_message::<TravelTo>()
        .init_resource::<MapMarks>()
        .init_resource::<MarkPopup>()
        .init_resource::<JustClosed>()
        .init_resource::<Preferences>()
        .init_resource::<CurrentDungeon>()
        .init_resource::<ButtonInput<MouseButton>>()
        .init_resource::<FullMap>()
        .add_systems(Update, (press_popup, open_on_click).chain());
    app.world_mut().resource_mut::<FullMap>().open = true;
    app
}

fn is_open(app: &App) -> bool {
    *app.world().resource::<MarkPopup>() != MarkPopup::Closed
}

/// The popup's box asks to close, as for Esc or a press elsewhere.
fn close(app: &mut App) {
    app.world_mut().write_message(UiEvent {
        id: UiId::new("place_mark", "box"),
        value: UiValue::Closed,
    });
}

/// The left button goes down, or up: a frame of its own.
fn button(app: &mut App, down: bool) {
    let mut mouse = app.world_mut().resource_mut::<ButtonInput<MouseButton>>();
    mouse.clear();
    if down {
        mouse.press(MouseButton::Left);
    } else {
        mouse.release(MouseButton::Left);
    }
}

/// A click on open land, reported as the button is let go.
fn click(app: &mut App) {
    button(app, true);
    app.update();
    button(app, false);
    report(app);
    app.update();
}

fn report(app: &mut App) {
    app.world_mut().write_message(FullMapClick {
        point: (5.0, 5.0),
        reach: 1.0,
        wild: false,
        at: Vec2::ZERO,
        on_poi: false,
        known: true,
    });
}

#[test]
fn the_click_after_esc_closed_a_popup_opens_another() {
    let mut app = app();
    click(&mut app);
    assert!(is_open(&app));
    close(&mut app);
    app.update();
    assert!(!is_open(&app));
    click(&mut app);
    assert!(is_open(&app));
}

#[test]
fn the_press_that_closed_a_popup_opens_no_other() {
    let mut app = app();
    click(&mut app);
    button(&mut app, true);
    close(&mut app);
    app.update();
    app.update();
    button(&mut app, false);
    report(&mut app);
    app.update();
    assert!(!is_open(&app));
    click(&mut app);
    assert!(is_open(&app), "the next click is its own");
}

#[test]
fn a_press_that_closed_a_popup_and_dragged_the_map_takes_no_later_click() {
    let mut app = app();
    click(&mut app);
    button(&mut app, true);
    close(&mut app);
    app.update();
    // Let go after a drag, which reports no click.
    button(&mut app, false);
    app.update();
    click(&mut app);
    assert!(is_open(&app));
}
