use shared::protocol::{PlaceAnswer, PlaceRefusal};

use super::*;

/// An app in which a debug tool's site has been asked for, connected.
fn having_asked() -> App {
    let mut app = App::new();
    app.add_message::<FromServer>()
        .insert_resource(ServerStatus::Connected)
        .insert_resource(Known {
            asked: Some(DevPlace::Site {
                kind: PoiKind::Castle,
                seed: 7,
                ruin: 0,
            }),
            ..default()
        })
        .add_systems(Update, note_told);
    app.update();
    app
}

fn asked(app: &App) -> bool {
    app.world().resource::<Known>().asked.is_some()
}

#[test]
fn a_refused_load_is_forgotten() {
    let mut app = having_asked();
    assert!(asked(&app), "until the server answers");
    let refused = PlaceAnswer::Refused(PlaceRefusal::UnknownWorld);
    app.world_mut()
        .write_message(FromServer(ServerMessage::DevPlace(refused)));
    app.update();
    assert!(!asked(&app));
}

#[test]
fn a_lost_connection_forgets_what_was_asked() {
    let mut app = having_asked();
    app.insert_resource(ServerStatus::Connecting);
    app.update();
    assert!(!asked(&app));
}
