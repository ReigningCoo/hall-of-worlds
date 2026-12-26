//! Trying the key to what lies beyond the Hall on the Astrolabe (endgame
//! decision 20). Whoever tries is told only whether something answers: never the
//! key, nor how near they were, and `TriedKey`'s `Debug` keeps what they tried
//! out of the log. It leads nowhere yet, and the gate their Astrolabe is set to
//! stays, so they leave the inn as ever.

use shared::protocol::{BeyondNews, GateNews};
use shared::rune::{TriedKey, try_key};

use crate::ServerWorld;
use crate::connections::Client;

/// A player at their Astrolabe tries these runes. `false` if the client has
/// gone.
pub(super) fn try_beyond(client: &mut Client, world: &ServerWorld, tried: TriedKey) -> bool {
    if !tried.can_be_tried(client.known_runes()) {
        return client.tell_astrolabe_news(GateNews::Unmoved);
    }
    let own = &mut client.endgame.saved;
    // Before the key is looked at, so that having to wait says nothing of it.
    match try_key(own.tries_whole, world.action_clock.ticks()) {
        Ok(whole) => own.tries_whole = whole,
        Err(ticks) => {
            let ticks = u32::try_from(ticks).unwrap_or(u32::MAX);
            return client.tell_beyond(BeyondNews::Resting { ticks });
        }
    }
    client.unsaved = true;
    client.put_back_astrolabe();
    client.tell_beyond(if world.dark_gates.is_key(tried) {
        BeyondNews::Answers
    } else {
        BeyondNews::Silent
    })
}

impl Client {
    /// Developer tools: as if the key were dialled, if they are at it.
    pub(super) fn key_dialled(&mut self) -> bool {
        if !self.at_astrolabe() {
            return self.tell_astrolabe_news(GateNews::Unmoved);
        }
        self.put_back_astrolabe();
        self.tell_beyond(BeyondNews::Answers)
    }

    fn tell_beyond(&self, news: BeyondNews) -> bool {
        self.tell_astrolabe_news(GateNews::Beyond(news))
    }
}
