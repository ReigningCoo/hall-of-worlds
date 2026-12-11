//! Items shown in chat: each one written in a line must be carried by the
//! speaker, and is kept as it is then, under a new id, in a store in memory
//! (the oldest forgotten past `MOST_CHAT_ITEMS`), for `LookUpItems`.

use std::collections::VecDeque;

use shared::chat::swap_items;
use shared::id::Id;
use shared::item::Item;
use shared::item_text::items_in;

use crate::connections::Client;

/// How many items shown in chat are kept, the oldest forgotten first.
pub(crate) const MOST_CHAT_ITEMS: usize = 4096;

/// Snapshots of items shown in chat, oldest first.
#[derive(Default)]
pub(crate) struct ChatItems {
    items: VecDeque<Item>,
}

impl ChatItems {
    /// Keeps these, forgetting the oldest past `MOST_CHAT_ITEMS`.
    pub(super) fn keep(&mut self, items: Vec<Item>) {
        for item in items {
            if self.items.len() == MOST_CHAT_ITEMS {
                self.items.pop_front();
            }
            self.items.push_back(item);
        }
    }

    /// The snapshot with this id, if still kept.
    pub(in crate::connections) fn find(&self, id: Id) -> Option<&Item> {
        self.items.iter().find(|item| item.id == id)
    }
}

/// The line with each item written in it swapped for a snapshot of it (alone,
/// under a new id), and the snapshots; `None` if one isn't carried.
pub(super) fn snapshot(client: &Client, text: &str) -> Option<(String, Vec<Item>)> {
    let mut snapshots = Vec::new();
    for id in items_in(text) {
        let mut item = client.inventory.find_within(id)?.alone();
        item.id = crate::ids::new_id();
        snapshots.push((id, item));
    }
    let swapped = swap_items(text, |id| {
        let found = snapshots.iter().find(|(old, _)| *old == id);
        found.map_or(id, |(_, item)| item.id)
    });
    Some((
        swapped,
        snapshots.into_iter().map(|(_, item)| item).collect(),
    ))
}
