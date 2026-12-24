//! What each player of a trade was last shown of it, and its version: a
//! number that moves on whenever either side changes, or anything offered
//! does (a bag emptied, a vessel poured out), wherever the change came from.
//! Moving on unlocks both sides, and locking in names the version it is for,
//! so nobody is ever held to something they haven't seen.

use shared::item::Item;
use shared::trade::{Offer, unchanged};

use super::Dealing;
use super::deal_tell::offered;
use crate::connections::Client;

/// One side of a trade as it was last shown.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Shown {
    offers: Vec<Offer>,
    items: Vec<Item>,
}

impl Shown {
    /// Whether `offers` of `items` is what was shown.
    fn still_is(&self, offers: &[Offer], items: &[Item]) -> bool {
        self.offers == offers
            && self.items.len() == items.len()
            && (self.items.iter().zip(items)).all(|(then, now)| unchanged(then, now))
    }
}

/// Looks at players `i` and `j`'s trade again: whether either side is no
/// longer as last shown. If so its version moves on and both are unlocked;
/// telling them is up to the caller.
pub(super) fn moved_on(clients: &mut [Client], i: usize, j: usize) -> bool {
    let mut changed = false;
    for k in [i, j] {
        let client = &mut clients[k];
        let Some(dealing) = &client.trade.dealing else {
            continue;
        };
        let items = offered(client, &dealing.side);
        if dealing.shown.still_is(&dealing.side.offers, &items) {
            continue;
        }
        changed = true;
        let offers = dealing.side.offers.clone();
        if let Some(dealing) = &mut client.trade.dealing {
            dealing.shown = Shown { offers, items };
        }
    }
    if changed {
        let version = |k: usize| clients[k].trade.dealing.as_ref().map_or(0, version_of);
        let next = version(i).max(version(j)).wrapping_add(1);
        for k in [i, j] {
            if let Some(dealing) = &mut clients[k].trade.dealing {
                dealing.version = next;
                dealing.side.locked = false;
            }
        }
    }
    changed
}

fn version_of(dealing: &Dealing) -> u32 {
    dealing.version
}
