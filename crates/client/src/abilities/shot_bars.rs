//! Ranged Attack's bars on the stack of progress bars (ranged weapons plan
//! PR 6): drawing, aiming or throwing as the server timed the wind-up, and
//! after the shot leaves (`Landed::Loosed`) reloading (spanning, for a
//! crossbow) for the rest of the time until the player can act again; the
//! wind-up's bar called off with it. Named for what is held.

use bevy::prelude::*;
use shared::ability::Ability;
use shared::energy::ACTION_TICKS_PER_SECOND;
use shared::item::Inventory;
use shared::protocol::{Landed, ServerMessage};
use shared::ranged::Family;

use crate::common::{ProgressAsk, ProgressFill};
use crate::connection::FromServer;
use crate::inventory::Carried;

/// The bars' keys.
const DRAW_KEY: &str = "shot-draw";
const RELOAD_KEY: &str = "shot-reload";

/// Bars at least this long, in seconds, are shown.
const SHORTEST: f64 = 0.3;
/// Reloads at least this long: the shot's own moment after loosing is in
/// every wait.
const SHORTEST_RELOAD: f64 = 0.5;

/// What the wind-up and the reload are called with what is held.
fn words(carried: &Inventory) -> (&'static str, &'static str) {
    let family = (carried.held_launcher()).map(|held| held.family());
    match family {
        Some(Family::Bow | Family::Sling | Family::SpearThrower) => ("Drawing", "Reloading"),
        Some(Family::Crossbow) => ("Aiming", "Spanning"),
        Some(Family::Blowgun) => ("Aiming", "Reloading"),
        _ => ("Throwing", "Reloading"),
    }
}

/// Opens the wind-up's bar as the server starts a shot, the reload's as it
/// leaves; calls the wind-up's off when cancelled or fizzled.
pub(super) fn show_shot_bars(
    mut from_server: MessageReader<FromServer>,
    carried: Res<Carried>,
    time: Res<Time>,
    // The reload's words and length, between the start and the loosing.
    mut reload: Local<Option<(&'static str, f64)>>,
    mut asks: MessageWriter<ProgressAsk>,
) {
    let now = time.elapsed_secs_f64();
    let seconds = |ticks: u32| f64::from(ticks) / ACTION_TICKS_PER_SECOND;
    for FromServer(message) in from_server.read() {
        match message {
            ServerMessage::AbilityStarted {
                who: None,
                ability: Ability::RangedAttack,
                lands_in,
                ready_in,
                ..
            } => {
                let (draw, reloading) = words(&carried.0);
                let wind_up = seconds(*lands_in);
                if wind_up >= SHORTEST {
                    let fill = ProgressFill::timed(now, wind_up);
                    asks.write(ProgressAsk::open(DRAW_KEY, draw, fill));
                }
                *reload = Some((reloading, seconds(*ready_in) - wind_up));
            }
            ServerMessage::AbilityLanded {
                who: None,
                landed: Landed::Loosed,
                ..
            } => {
                if let Some((words, left)) = reload.take()
                    && left >= SHORTEST_RELOAD
                {
                    let fill = ProgressFill::timed(now, left);
                    asks.write(ProgressAsk::open(RELOAD_KEY, words, fill));
                }
            }
            ServerMessage::AbilityLanded {
                who: None,
                landed: Landed::Cancelled | Landed::Fizzled,
                ..
            } if reload.is_some() => {
                *reload = None;
                asks.write(ProgressAsk::Cancel(DRAW_KEY.to_owned()));
            }
            _ => {}
        }
    }
}
