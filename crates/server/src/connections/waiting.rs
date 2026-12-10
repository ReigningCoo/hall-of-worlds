//! How much each client has queued up and not yet done (`Client::waiting`),
//! for the slow-frame warning and the debug API's `server.state`.

use super::{Client, Connections};

impl Client {
    /// How many things it asked to do are waiting their turn.
    pub(crate) fn waiting_len(&self) -> usize {
        self.waiting.len()
    }
}

impl Connections {
    /// The longest any client's queue is.
    pub(crate) fn most_waiting(&self) -> usize {
        self.clients
            .iter()
            .map(Client::waiting_len)
            .max()
            .unwrap_or(0)
    }
}
