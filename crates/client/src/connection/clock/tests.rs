use super::*;

#[test]
fn losing_the_server_leaves_nothing_paused() {
    let mut app = App::new();
    app.insert_resource(ServerClock {
        paused: true,
        can_pause: true,
        ..default()
    })
    .add_observer(nothing_paused);
    app.world_mut().trigger(ConnectionGone);
    let clock = app.world().resource::<ServerClock>();
    assert!(!clock.paused && !clock.can_pause);
}
