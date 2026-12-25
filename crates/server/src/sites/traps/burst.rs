//! A trap's burst shown (traps plan PR 8): the fire, spores or dust over its
//! cells, kept while it lasts and told to each player as they come to see
//! it: only the open cells in their sight, each once a map, with the time
//! left, so one coming round a corner later sees oil still burning and one
//! next door never learns of it. In their own visit's cells (a cutout's in
//! the wilderness too), for the client to draw.

use std::collections::{BTreeMap, BTreeSet};

use shared::id::Id;
use shared::protocol::{ServerMessage, SpellNews};
use shared::trap::{Burst, TrapBurst};

use super::{TrapNow, TrapPlace};
use crate::ServerWorld;
use crate::connections::Client;

/// A burst showing over `cells` of `place` until `until_ms`.
#[derive(Clone, Debug)]
pub(crate) struct Showing {
    place: TrapPlace,
    cells: Vec<(i32, i32)>,
    burst: Burst,
    until_ms: u64,
    /// How long it lasts in all, in seconds.
    seconds: u16,
    /// Not told yet: this is the tick it went off in.
    fresh: bool,
    /// The cells each player's client was told of, on which of its maps.
    told: BTreeMap<Id, (u32, BTreeSet<(i32, i32)>)>,
}

impl Showing {
    pub(super) fn new(
        place: TrapPlace,
        cells: Vec<(i32, i32)>,
        (burst, seconds): (Burst, u16),
        now: TrapNow,
    ) -> Self {
        Self {
            place,
            cells,
            burst,
            until_ms: now.ms + u64::from(seconds) * 1000,
            seconds,
            fresh: true,
            told: BTreeMap::new(),
        }
    }

    /// The seconds to show it for from `now_ms`: all of them only in the
    /// tick it goes off, which is how a client knows to sound it.
    fn left(&self, now_ms: u64) -> u16 {
        if self.fresh {
            return self.seconds;
        }
        let left = self.until_ms.saturating_sub(now_ms).div_ceil(1000);
        let most = self.seconds.saturating_sub(1).max(1);
        u16::try_from(left).unwrap_or(most).clamp(1, most)
    }

    /// Tells `client` the cells they see now and weren't told of.
    fn tell(&mut self, client: &mut Client, now_ms: u64) {
        let (id, map) = (client.entity_id(), client.map);
        let Some(visit) = client.visit.as_mut() else {
            return;
        };
        let (was, told) = self.told.entry(id).or_insert((map, BTreeSet::new()));
        if *was != map {
            // On another map since, their client has forgotten it.
            (*was, *told) = (map, BTreeSet::new());
        }
        let mut cells = Vec::new();
        for &cell in &self.cells {
            if told.contains(&cell) {
                continue;
            }
            let Some((x, y)) = visit.visit_cell(self.place, cell) else {
                continue;
            };
            if visit.cells().is_open(x, y) && visit.can_see(x, y) {
                told.insert(cell);
                cells.push((x, y));
            }
        }
        if cells.is_empty() {
            return;
        }
        let news = TrapBurst {
            cells,
            burst: self.burst,
            seconds: self.left(now_ms),
        };
        let news = ServerMessage::Spell(SpellNews::TrapBurst(news));
        client.link.send(&news);
    }
}

/// Every tick, once traps have gone off: each burst still showing is told
/// to whoever has come to see it.
pub(super) fn tell_bursts(world: &mut ServerWorld, clients: &mut [Client], now: TrapNow) {
    let showing = &mut world.traps.showing;
    showing.retain(|burst| burst.until_ms > now.ms);
    for burst in showing {
        for client in clients.iter_mut().filter(|client| !client.is_gone()) {
            burst.tell(client, now.ms);
        }
        burst.fresh = false;
    }
}
