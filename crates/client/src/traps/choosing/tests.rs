use super::*;
use crate::common::esc_for_test::press_esc;

fn set_up(app: &mut App, choosing: Choosing) {
    app.insert_resource(choosing)
        .add_message::<TakeStep>()
        .add_message::<TravelTo>();
    add(app);
}

#[test]
fn esc_stops_choosing_before_the_menu_sees_it() {
    let (app, menu_saw) = press_esc(|app| set_up(app, Choosing::Disarm));
    assert!(!menu_saw);
    assert_eq!(*app.world().resource::<Choosing>(), Choosing::Off);
}

#[test]
fn esc_goes_to_the_menu_when_not_choosing() {
    let (_, menu_saw) = press_esc(|app| set_up(app, Choosing::Off));
    assert!(menu_saw);
}
