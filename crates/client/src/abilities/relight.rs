//! Relighting a dark gate as the server times it (`RelightNews`, endgame): a
//! bar on the stack of progress bars, and the player busy meanwhile, so
//! moving or Esc calls it off as it does any wind-up (`cancel.rs`).

use bevy::prelude::*;
use shared::energy::ACTION_TICKS_PER_SECOND;
use shared::protocol::{GateNews, RelightNews, ServerMessage};

use crate::common::{
    CancelledEnergy, OwnAbility, PlayerSpeed, ProgressAsk, ProgressFill, SpentEnergy,
};
use crate::connection::FromServer;

/// The bar's key.
const KEY: &str = "relight";

/// Opens the bar as it begins, and finishes or calls it off with it.
pub(super) fn show_relighting(
    mut from_server: MessageReader<FromServer>,
    (time, speed): (Res<Time>, Res<PlayerSpeed>),
    mut own: ResMut<OwnAbility>,
    mut open: Local<bool>,
    mut asks: MessageWriter<ProgressAsk>,
    mut spent: MessageWriter<SpentEnergy>,
    mut cancelled: MessageWriter<CancelledEnergy>,
) {
    let now = time.elapsed_secs_f64();
    for FromServer(message) in from_server.read() {
        let news = match message {
            ServerMessage::Gates(GateNews::Relight(news)) => *news,
            // Dead: `use_ability` clears the rest.
            ServerMessage::Killed { .. } | ServerMessage::Welcome { .. } => RelightNews::Stopped,
            _ => continue,
        };
        match news {
            RelightNews::Started { ticks } => {
                let seconds = f64::from(ticks) / ACTION_TICKS_PER_SECOND;
                spent.write(SpentEnergy(ticks.saturating_mul(speed.0)));
                *own = OwnAbility {
                    started: now,
                    lands: now + seconds,
                    ready: now + seconds,
                    asked_until: 0.0,
                    begun: None,
                    casting: own.casting,
                };
                let fill = ProgressFill::timed(now, seconds);
                asks.write(ProgressAsk::open(KEY, "Relighting the gate", fill));
                *open = true;
            }
            RelightNews::Done if *open => {
                *open = false;
                asks.write(ProgressAsk::Finish(KEY.to_owned()));
            }
            RelightNews::Stopped | RelightNews::NotDark if *open => {
                *open = false;
                asks.write(ProgressAsk::Cancel(KEY.to_owned()));
                // Unless the player called it off here, paying for that.
                if own.is_winding_up(now) {
                    (own.lands, own.ready) = (now, now);
                    cancelled.write(CancelledEnergy(0));
                }
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests;
