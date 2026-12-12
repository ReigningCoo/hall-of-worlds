//! Chat (`shared::chat`): lines checked as they arrive (`ask.rs`: length,
//! speed, the speaker's role, the items written in them, `/claim`), queued on
//! the speaker's `Client`, then delivered once every client's messages this
//! tick have been read (`deliver.rs`), when everyone can be reached. Items
//! shown in chat are snapshots kept in memory (`items.rs`), so `LookUpItems`
//! shows them as they were when said.

mod ask;
mod claim;
mod deliver;
mod items;

use shared::chat::ChatRate;
use shared::item::Item;

pub(super) use ask::ask_chat;
pub(super) use deliver::deliver_chat;
pub(crate) use items::ChatItems;

/// A client's chat: how fast it has been talking, and its lines checked
/// this tick, waiting to be delivered.
#[derive(Default)]
pub(crate) struct Chat {
    rate: ChatRate,
    queued: Vec<Queued>,
}

/// A line checked and waiting: what kind, the words (items written in them
/// already the snapshots' ids) and the snapshots.
struct Queued {
    kind: Kind,
    text: String,
    items: Vec<Item>,
}

/// Who a line is for.
enum Kind {
    Say,
    Me,
    /// The player named so (as typed).
    Tell(String),
    /// The speaker's group (`super::group`).
    Group,
}

#[cfg(test)]
mod tests;
