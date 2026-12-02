//! Setting a shield on the ground or taking one up (shields plan PR 8): the
//! server times it (`ServerMessage::Shield`), shown on the stack of progress
//! bars; moving calls it off (`ClientMessage::CancelAbility`), as it does a
//! wind-up.

use bevy::prelude::*;
use shared::energy::ACTION_TICKS_PER_SECOND;
use shared::protocol::{ClientMessage, ServerMessage, ShieldNews};

use crate::common::{ProgressAsk, ProgressFill};
use crate::connection::{FromServer, ToServer};
use crate::player::{TakeStep, TravelTo, Walking};

/// The bar's key.
const KEY: &str = "shield";

/// Opens the bar when the server begins one, ends it when it is done or
/// called off, and calls it off when the player moves.
pub(super) fn show_placing(
    mut from_server: MessageReader<FromServer>,
    (mut steps, mut walking, mut journeys): (
        MessageReader<TakeStep>,
        MessageReader<Walking>,
        MessageReader<TravelTo>,
    ),
    time: Res<Time>,
    mut open: Local<bool>,
    mut asks: MessageWriter<ProgressAsk>,
    mut to_server: MessageWriter<ToServer>,
) {
    let now = time.elapsed_secs_f64();
    for FromServer(message) in from_server.read() {
        let ServerMessage::Shield(news) = message else {
            continue;
        };
        match news {
            ShieldNews::Started { placing, takes, .. } => {
                let seconds = f64::from(*takes) / ACTION_TICKS_PER_SECOND;
                let text = match placing {
                    true => "Setting the shield down",
                    false => "Taking the shield up",
                };
                asks.write(ProgressAsk::open(
                    KEY,
                    text,
                    ProgressFill::timed(now, seconds),
                ));
                *open = true;
            }
            ShieldNews::Done => {
                asks.write(ProgressAsk::Finish(KEY.to_owned()));
                *open = false;
            }
            ShieldNews::CalledOff => {
                asks.write(ProgressAsk::Cancel(KEY.to_owned()));
                *open = false;
            }
        }
    }
    let moving = steps.read().count() + walking.read().count() + journeys.read().count() > 0;
    if moving && *open {
        to_server.write(ToServer(ClientMessage::CancelAbility));
        asks.write(ProgressAsk::Cancel(KEY.to_owned()));
        *open = false;
    }
}
