//! The player's own long wind-ups on the stack of progress bars (action
//! feedback plan PR 3): an ability taking `LONG` or more to land (Fell Tree's
//! blows, Cut Kindling) shows a bar named for it, filling as the server timed
//! it and finishing as it lands, called off with it. Spells have their own
//! (`cast_bar.rs`), and so do shots (`shot_bars.rs`); others' wind-ups aimed
//! at the player stay under their tokens (`entities`).

use bevy::prelude::*;
use shared::ability::Ability;
use shared::energy::ACTION_TICKS_PER_SECOND;
use shared::protocol::{Landed, ServerMessage};

use crate::common::{ProgressAsk, ProgressFill};
use crate::connection::FromServer;

/// The bar's key.
const KEY: &str = "wind-up";

/// Wind-ups at least this long, in seconds, get a bar.
pub(super) const LONG: f64 = 1.0;

/// Whether an ability's wind-up of `seconds` shows a bar.
pub(super) fn shows(ability: Ability, seconds: f64) -> bool {
    !matches!(ability, Ability::Magic | Ability::RangedAttack) && seconds >= LONG
}

/// Opens a bar for each long wind-up the server starts; calls it off when
/// cancelled. A timed bar finishes by itself as the wind-up lands.
pub(super) fn show_wind_up_bar(
    mut from_server: MessageReader<FromServer>,
    time: Res<Time>,
    mut open: Local<bool>,
    mut asks: MessageWriter<ProgressAsk>,
) {
    let now = time.elapsed_secs_f64();
    for FromServer(message) in from_server.read() {
        match message {
            ServerMessage::AbilityStarted {
                who: None,
                ability,
                lands_in,
                ..
            } => {
                let seconds = f64::from(*lands_in) / ACTION_TICKS_PER_SECOND;
                *open = shows(*ability, seconds);
                if *open {
                    let fill = ProgressFill::timed(now, seconds);
                    asks.write(ProgressAsk::open(KEY, ability.name(), fill));
                }
            }
            ServerMessage::AbilityLanded {
                who: None,
                landed: Landed::Cancelled | Landed::Fizzled,
                ..
            } if *open => {
                *open = false;
                asks.write(ProgressAsk::Cancel(KEY.to_owned()));
            }
            ServerMessage::AbilityLanded { who: None, .. } => *open = false,
            _ => {}
        }
    }
}
