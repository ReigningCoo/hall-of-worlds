//! A cast's gestures told (animation plan PR 5): to the caster at once, and
//! kept for everyone who sees them (`entities::sync`).

use shared::protocol::{CastNews, ServerMessage};

use super::super::Client;

impl Client {
    /// Tells the player their cast's news and keeps it for onlookers.
    pub(crate) fn tell_cast(&mut self, news: CastNews) {
        self.link.send(&ServerMessage::Cast(None, news.clone()));
        self.cast_news.push(news);
    }
}
