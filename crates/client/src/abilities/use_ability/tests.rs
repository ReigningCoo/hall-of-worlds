use bevy::prelude::*;
use shared::ability::Ability;
use shared::protocol::{Landed, ServerMessage};

use super::take_timing;
use crate::abilities::manual::Manual;
use crate::common::{OwnAbility, PlayerSpeed, WorkEnergy};
use crate::connection::FromServer;

fn app() -> App {
    let mut app = App::new();
    app.init_resource::<Time>()
        .init_resource::<PlayerSpeed>()
        .init_resource::<OwnAbility>()
        .init_resource::<Manual>()
        .add_message::<FromServer>()
        .add_message::<WorkEnergy>()
        .add_systems(Update, take_timing);
    app
}

fn began(ability: Ability) -> ServerMessage {
    ServerMessage::AbilityStarted {
        who: None,
        ability,
        target: None,
        lands_in: 5,
        ready_in: 10,
    }
}

/// Whether a spell is still going once the server has said this too.
fn casting_after(app: &mut App, message: ServerMessage) -> bool {
    app.world_mut().write_message(FromServer(message));
    app.update();
    app.world().resource::<OwnAbility>().casting
}

fn called_off() -> ServerMessage {
    ServerMessage::AbilityLanded {
        who: None,
        target: None,
        landed: Landed::Cancelled,
    }
}

#[test]
fn a_spell_goes_on_through_other_abilities_until_the_server_says_it_is_over() {
    let mut app = app();
    assert!(casting_after(&mut app, began(Ability::Magic)));
    assert!(casting_after(&mut app, began(Ability::Attack)));
    let called_off_attack = casting_after(&mut app, called_off());
    assert!(
        called_off_attack,
        "the attack was called off, not the spell"
    );
    assert!(!casting_after(&mut app, ServerMessage::CastEnded));
}

#[test]
fn a_spell_called_off_or_died_with_is_over() {
    let mut app = app();
    assert!(casting_after(&mut app, began(Ability::Magic)));
    assert!(!casting_after(&mut app, called_off()));
    assert!(casting_after(&mut app, began(Ability::Magic)));
    let killed = ServerMessage::Killed { permanent: false };
    assert!(!casting_after(&mut app, killed));
}

#[test]
fn nothing_is_owed_after_dying() {
    let mut app = app();
    casting_after(&mut app, began(Ability::Attack));
    assert!(app.world().resource::<OwnAbility>().ready > 0.0);
    casting_after(&mut app, ServerMessage::Killed { permanent: false });
    let now = app.world().resource::<Time>().elapsed_secs_f64();
    let own = app.world().resource::<OwnAbility>();
    assert!(own.lands <= now && own.ready <= now);
    let work = app.world().resource::<Messages<WorkEnergy>>();
    let said: Vec<_> = work.iter_current_update_messages().collect();
    assert_eq!(said, vec![&WorkEnergy::Forgiven]);
}

#[test]
fn work_the_server_calls_off_gives_its_time_back() {
    let mut app = app();
    casting_after(&mut app, began(Ability::Cook));
    casting_after(&mut app, called_off());
    let work = app.world().resource::<Messages<WorkEnergy>>();
    let said: Vec<_> = work.iter_current_update_messages().collect();
    let penalty = shared::combat::CANCEL_PENALTY;
    assert_eq!(said, vec![&WorkEnergy::CalledOff { penalty }]);
}
