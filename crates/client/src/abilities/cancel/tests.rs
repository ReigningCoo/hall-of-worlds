use super::*;
use crate::common::esc_for_test::press_esc;

/// What `cancel_by_escape` needs, with an ability landing at `lands`.
fn set_up(app: &mut App, lands: f64) {
    app.init_resource::<Time>()
        .init_resource::<DebugMenu>()
        .init_resource::<FullMap>()
        .init_resource::<Manual>()
        .init_resource::<ShotAim>()
        .insert_resource(SystemMenu::Closed)
        .insert_resource(OwnAbility {
            lands,
            ready: lands,
            ..default()
        })
        .add_message::<StopApproach>()
        .add_message::<ToServer>()
        .add_message::<WorkEnergy>();
    add(app);
}

#[test]
fn esc_calls_off_a_wind_up_before_the_menu_sees_it() {
    let (app, menu_saw) = press_esc(|app| set_up(app, 10.0));
    assert!(!menu_saw);
    assert!(!app.world().resource::<OwnAbility>().is_winding_up(0.0));
    let sent = app.world().resource::<Messages<ToServer>>();
    let mut sent = sent.iter_current_update_messages();
    assert!(matches!(
        sent.next(),
        Some(ToServer(ClientMessage::CancelAbility))
    ));
}

#[test]
fn esc_goes_to_the_menu_with_nothing_to_call_off() {
    let (_, menu_saw) = press_esc(|app| set_up(app, 0.0));
    assert!(menu_saw);
}
