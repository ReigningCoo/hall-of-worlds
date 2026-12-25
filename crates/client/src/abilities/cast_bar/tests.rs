use shared::spell::Spell;

use super::*;
use crate::connection::welcome_for_test;

/// An app with the bar open for a spell just begun.
fn casting_app() -> App {
    let mut app = App::new();
    app.init_resource::<Time>()
        .init_resource::<CharacterSheet>()
        .init_resource::<Wording>()
        .insert_resource(CastBar {
            asked: Some(Asked::Design(Spell::new(Vec::new()))),
            ..default()
        })
        .add_message::<FromServer>()
        .add_message::<ProgressAsk>()
        .add_observer(stop_with_connection)
        .add_systems(Update, show_cast_bar);
    told(&mut app, started(Ability::Magic));
    assert!(is_open(&app));
    app
}

fn told(app: &mut App, message: ServerMessage) {
    app.world_mut().write_message(FromServer(message));
    app.update();
}

fn is_open(app: &App) -> bool {
    app.world().resource::<CastBar>().open.is_some()
}

fn started(ability: Ability) -> ServerMessage {
    ServerMessage::AbilityStarted {
        who: None,
        ability,
        target: None,
        lands_in: 20,
        ready_in: 20,
    }
}

fn landed(landed: Landed) -> ServerMessage {
    ServerMessage::AbilityLanded {
        who: None,
        target: None,
        landed,
    }
}

#[test]
fn the_bar_goes_with_the_connection_and_with_the_players_life() {
    let mut app = casting_app();
    app.world_mut().trigger(ConnectionGone);
    assert!(!is_open(&app));

    for message in [
        welcome_for_test(),
        ServerMessage::Killed { permanent: false },
    ] {
        let mut app = casting_app();
        told(&mut app, message);
        assert!(!is_open(&app));
    }
}

#[test]
fn only_the_spell_itself_called_off_ends_it() {
    let mut app = casting_app();
    told(&mut app, landed(Landed::Cancelled));
    assert!(!is_open(&app));

    // Another ability begun over the spell's later steps, and called off.
    let mut app = casting_app();
    told(&mut app, started(Ability::Attack));
    told(&mut app, landed(Landed::Cancelled));
    assert!(is_open(&app));
    told(&mut app, ServerMessage::CastEnded);
    assert!(!is_open(&app));
}
