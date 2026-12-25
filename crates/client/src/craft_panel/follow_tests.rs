//! A run followed to its end, whichever way it ends.

use bevy::ecs::system::RunSystemOnce;
use bevy::prelude::*;
use shared::ability::Ability;
use shared::id::Id;
use shared::item::{Item, ItemKind, Quality};
use shared::protocol::{ClientMessage, Landed, ServerMessage};

use super::follow::{Step, step};
use super::made_plan::Plan;
use super::{RunNews, Running, stop_run};
use crate::common::TimeFree;
use crate::connection::{FromServer, ToServer};
use crate::notices::Notify;

impl Plan for () {}

const NOW: (Ability, f64) = (Ability::Pottery, 10.0);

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

/// Another ability's landing stands in for the craft's own, `left` to go.
fn after(run: &mut Running<()>, message: &ServerMessage, left: Option<u32>) -> Step {
    step(run, message, NOW, &mut |_, _| left)
}

#[test]
fn a_run_goes_on_while_more_are_left() {
    let mut run = Running::asked(1.0, ());
    assert_eq!(
        after(&mut run, &started(Ability::Cook), None),
        Step::Nothing
    );
    assert!(!run.started, "another craft's");
    assert_eq!(after(&mut run, &started(Ability::Pottery), None), Step::On);
    assert!(run.started);
    let own = landed(Landed::Door { left: 1 });
    assert_eq!(after(&mut run, &own, None), Step::Nothing, "not its own");
    assert_eq!(after(&mut run, &own, Some(2)), Step::On);
    assert_eq!(
        (run.started, run.asked),
        (false, 10.0),
        "the next one asked"
    );
    assert_eq!(after(&mut run, &own, Some(0)), Step::Over);
}

#[test]
fn a_run_ends_called_off_or_come_to_nothing() {
    let mut run = Running::asked(1.0, ());
    let fizzled = landed(Landed::Fizzled);
    assert_eq!(after(&mut run, &fizzled, None), Step::Nothing, "a blow's");
    after(&mut run, &started(Ability::Pottery), None);
    assert_eq!(after(&mut run, &fizzled, None), Step::Stopped);
    assert_eq!(
        after(&mut run, &landed(Landed::Cancelled), None),
        Step::Over
    );
}

#[test]
fn a_run_ends_with_the_players_life() {
    let mut run = Running::asked(1.0, ());
    after(&mut run, &started(Ability::Pottery), None);
    let killed = ServerMessage::Killed { permanent: false };
    assert_eq!(after(&mut run, &killed, None), Step::Over);
}

/// The panels' own system, as each has one.
fn follow(mut news: RunNews, mut run: ResMut<Run>) {
    if let Some(now) = news.follow(run.0.as_ref(), Ability::Pottery, |_, _| None) {
        run.0 = now;
    }
}

#[derive(Resource)]
struct Run(Option<Running<()>>);

/// A run asked for at 0 s, followed; the player has time from `free`.
fn app(free: f64) -> App {
    let mut app = App::new();
    app.init_resource::<Time>()
        .insert_resource(TimeFree(free))
        .insert_resource(Run(Some(Running::asked(0.0, ()))))
        .add_message::<FromServer>()
        .add_message::<ToServer>()
        .add_message::<Notify>()
        .add_systems(Update, follow);
    app
}

fn wait(app: &mut App, seconds: f32) {
    let mut time = app.world_mut().resource_mut::<Time>();
    time.advance_by(std::time::Duration::from_secs_f32(seconds));
    app.update();
}

fn sent(app: &mut App) -> Vec<ClientMessage> {
    let mut messages = app.world_mut().resource_mut::<Messages<ToServer>>();
    messages.drain().map(|ToServer(message)| message).collect()
}

#[test]
fn a_run_waits_while_time_is_owed_then_is_given_up_and_taken_back() {
    let mut app = app(10.0);
    wait(&mut app, 12.0);
    assert!(app.world().resource::<Run>().0.is_some(), "2 s it could");
    assert!(sent(&mut app).is_empty());
    wait(&mut app, 2.0);
    assert!(app.world().resource::<Run>().0.is_none());
    assert_eq!(sent(&mut app), vec![ClientMessage::WithdrawAbility]);
}

#[test]
fn stop_before_a_run_begins_takes_it_back() {
    let mut app = app(10.0);
    let stop = |mut run: ResMut<Run>, mut to_server: MessageWriter<ToServer>| {
        stop_run(&mut run.0, &mut to_server);
    };
    app.world_mut().run_system_once(stop).unwrap();
    assert!(app.world().resource::<Run>().0.is_none(), "free again");
    assert_eq!(sent(&mut app).len(), 2);
    // One under way ends when the server says so.
    let mut run = Running::asked(0.0, ());
    run.started = true;
    app.insert_resource(Run(Some(run)));
    app.world_mut().run_system_once(stop).unwrap();
    assert!(app.world().resource::<Run>().0.is_some());
    assert_eq!(sent(&mut app), vec![ClientMessage::CancelAbility]);
}

#[test]
fn a_run_shows_what_the_server_says_it_made() {
    let shown = Item::new(Id::for_test(1), ItemKind::Vest);
    let mut really = Item::new(Id::for_test(2), ItemKind::Vest);
    really.quality = Some(Quality::Epic);
    let mut run = Running::asked(1.0, shown);
    let made = ServerMessage::Made(Box::new(really.clone()));
    let mut shown_now = None;
    step(&mut run, &started(Ability::Pottery), NOW, &mut |_, _| None);
    assert_eq!(step(&mut run, &made, NOW, &mut |_, _| None), Step::On);
    let own = landed(Landed::Door { left: 1 });
    step(&mut run, &own, NOW, &mut |_, planned| {
        shown_now = planned.cloned();
        Some(1)
    });
    assert_eq!(shown_now, Some(really));
}
