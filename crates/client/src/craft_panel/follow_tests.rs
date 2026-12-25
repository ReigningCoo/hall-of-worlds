//! A run followed to its end, whichever way it ends.

use shared::ability::Ability;
use shared::id::Id;
use shared::item::{Item, ItemKind, Quality};
use shared::protocol::{Landed, ServerMessage};

use super::Running;
use super::follow::{Step, step};
use super::made_plan::Plan;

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
