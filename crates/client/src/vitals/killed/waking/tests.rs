use std::time::Duration;

use shared::inn::{RoomTiers, UPSTAIRS, waking_cell};
use shared::protocol::LevelInfo;
use shared::spot::Spot;

use super::*;

fn arrives(kind: LevelKind, cell: (i64, i64)) -> ServerMessage {
    ServerMessage::EnterLevel(LevelInfo {
        kind,
        ruined: false,
        building: true,
        index: UPSTAIRS,
        levels: 2,
        basement: false,
        bounds: (0, 0, 41, 50),
        arrival: Spot::middle_of(cell),
        entering_site: true,
        place_name: None,
        ground: default(),
    })
}

fn by_their_bed() -> (i64, i64) {
    waking_cell(RoomTiers::default(), &[]).expect("a bed to wake in")
}

/// The game with the player, told these messages in one frame.
fn told(messages: Vec<ServerMessage>) -> App {
    let mut app = App::new();
    app.add_message::<FromServer>()
        .init_resource::<Time>()
        .init_resource::<Preferences>()
        .init_resource::<Killed>()
        .add_systems(Update, (put_to_bed, get_up).chain());
    let (x, y) = by_their_bed();
    app.world_mut().spawn((Player, MapPosition { x, y }));
    app.world_mut().resource_mut::<Killed>().shown = Some("killed");
    for message in messages {
        app.world_mut().write_message(FromServer(message));
    }
    app.update();
    app
}

fn died_and_woke() -> App {
    told(vec![
        ServerMessage::Killed { permanent: false },
        arrives(LevelKind::Inn, by_their_bed()),
    ])
}

fn lies(app: &mut App) -> Option<f32> {
    let mut abed = app.world_mut().query::<&Abed>();
    abed.single(app.world()).ok().map(|abed| abed.risen)
}

fn passes(app: &mut App, seconds: f32) {
    let mut time = app.world_mut().resource_mut::<Time>();
    time.advance_by(Duration::from_secs_f32(seconds));
    app.update();
}

#[test]
fn they_lie_until_ok_and_then_get_up() {
    let mut app = died_and_woke();
    passes(&mut app, 60.0);
    assert_eq!(lies(&mut app), Some(0.0));
    app.world_mut().resource_mut::<Killed>().shown = None;
    passes(&mut app, 1.0);
    assert!(lies(&mut app).is_some_and(|risen| risen > 0.4 && risen < 0.6));
    passes(&mut app, 1.1);
    assert_eq!(lies(&mut app), None);
}

#[test]
fn walking_off_or_reduce_motion_has_them_up_at_once() {
    let mut app = died_and_woke();
    app.world_mut().resource_mut::<Killed>().shown = None;
    passes(&mut app, 0.1);
    let mut at = app.world_mut().query::<&mut MapPosition>();
    at.single_mut(app.world_mut()).unwrap().x += 1;
    passes(&mut app, 0.3);
    assert_eq!(lies(&mut app), None);

    let mut app = died_and_woke();
    let mut preferences = app.world_mut().resource_mut::<Preferences>();
    preferences.graphics.reduce_motion = true;
    passes(&mut app, 0.1);
    assert_eq!(lies(&mut app), Some(0.0));
    app.world_mut().resource_mut::<Killed>().shown = None;
    passes(&mut app, 0.01);
    assert_eq!(lies(&mut app), None);
}

#[test]
fn nobody_is_put_to_bed_but_by_dying_and_waking_beside_theirs() {
    let died = || ServerMessage::Killed { permanent: false };
    let bed = by_their_bed();
    let others = [
        vec![arrives(LevelKind::Inn, bed)],
        vec![
            ServerMessage::Killed { permanent: true },
            arrives(LevelKind::Inn, bed),
        ],
        vec![died(), arrives(LevelKind::Inn, (0, 0))],
        vec![
            died(),
            arrives(LevelKind::Inn, bed),
            arrives(LevelKind::Inn, (0, 0)),
        ],
    ];
    for messages in others {
        assert_eq!(lies(&mut told(messages)), None);
    }
}
