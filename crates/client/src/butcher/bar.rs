//! The bar while taking a part (`progress`): "Butchering Wolf Pelt" from
//! when the server says it has begun (`ButcherNews::Started`, with its time)
//! until it is taken, called off if it is refused then.

use bevy::prelude::*;
use shared::energy::ACTION_TICKS_PER_SECOND;
use shared::protocol::{ButcherNews, ServerMessage};

use super::panel::ButcherPanel;
use crate::common::{ProgressAsk, ProgressFill};
use crate::connection::FromServer;

/// The bar's key.
const KEY: &str = "butcher";

/// Opens the bar as a part's taking begins, finishes it as it is taken and
/// calls it off when refused.
pub(super) fn show_bar(
    mut from_server: MessageReader<FromServer>,
    time: Res<Time>,
    panel: Res<ButcherPanel>,
    mut open: Local<bool>,
    mut asks: MessageWriter<ProgressAsk>,
) {
    for FromServer(message) in from_server.read() {
        let ServerMessage::Butcher(news) = message else {
            continue;
        };
        match news {
            &ButcherNews::Started {
                corpse,
                slot,
                takes,
            } => {
                let seconds = f64::from(takes) / ACTION_TICKS_PER_SECOND;
                let name = panel.name_of(corpse, slot);
                let text =
                    name.map_or("Butchering".to_owned(), |name| format!("Butchering {name}"));
                let fill = ProgressFill::timed(time.elapsed_secs_f64(), seconds);
                asks.write(ProgressAsk::open(KEY, text, fill));
                *open = true;
            }
            ButcherNews::Taken { .. } if *open => {
                *open = false;
                asks.write(ProgressAsk::Finish(KEY.to_owned()));
            }
            ButcherNews::Refused { slot: Some(_), .. } if *open => {
                *open = false;
                asks.write(ProgressAsk::Cancel(KEY.to_owned()));
            }
            _ => {}
        }
    }
}
