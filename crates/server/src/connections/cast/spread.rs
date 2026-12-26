//! What a spell's wheres hit, kept to a number the server can work through
//! and clients can draw: each hit leads on to hits of its own, so several
//! wheres in a row soon make thousands. Two alike are kept once, as
//! nothing after could tell them apart; beyond `MOST_HITS`, those nearest
//! to where the spell was aimed are kept, in the order they were hit. For
//! players' spells and mobs' alike.

use std::collections::HashSet;

use shared::facing::Heading;
use shared::id::Id;
use shared::spot::Spot;

use super::Aimed;

/// The most hits one where, or all of a step's together, passes on (a first
/// guess).
pub(super) const MOST_HITS: usize = 500;

/// The most wheres and missiles of one step drawn for clients (a first guess):
/// the rest hit all the same.
pub(super) const MOST_SHOWN: usize = 200;

/// What tells two hits apart for anything that follows from them. Where they
/// came from doesn't: of two alike, the first is kept.
type Alike = (Option<Id>, Spot, i32, Heading);

fn alike(hit: &Aimed) -> Alike {
    (hit.creature, hit.at, hit.height, hit.heading)
}

/// Hits being gathered: never more than twice `MOST_HITS` at once.
pub(super) struct Spread {
    kept: Vec<Aimed>,
    seen: HashSet<Alike>,
    /// Where the spell was aimed, or the first hit.
    centre: Option<Spot>,
}

impl Spread {
    /// None yet, of a spell aimed at `centre` (`None`: at the first hit).
    pub fn new(centre: Option<Spot>) -> Self {
        Self {
            kept: Vec::new(),
            seen: HashSet::new(),
            centre,
        }
    }

    pub fn extend(&mut self, hits: impl IntoIterator<Item = Aimed>) {
        for hit in hits {
            self.centre.get_or_insert(hit.at);
            if !self.seen.insert(alike(&hit)) {
                continue;
            }
            self.kept.push(hit);
            if self.kept.len() >= 2 * MOST_HITS {
                self.trim();
            }
        }
    }

    /// Everything kept, `MOST_HITS` at most.
    pub fn done(mut self) -> Vec<Aimed> {
        self.trim();
        self.kept
    }

    /// Down to the `MOST_HITS` nearest, the earlier of two as near.
    fn trim(&mut self) {
        let Some(centre) = self.centre.filter(|_| self.kept.len() > MOST_HITS) else {
            return;
        };
        let mut order: Vec<usize> = (0..self.kept.len()).collect();
        order.sort_by_key(|&index| self.kept[index].at.distance_squared(centre));
        order.truncate(MOST_HITS);
        order.sort_unstable();
        self.kept = order.into_iter().map(|index| self.kept[index]).collect();
        self.seen = self.kept.iter().map(alike).collect();
    }
}

#[cfg(test)]
mod tests;
