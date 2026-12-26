//! `CorpseSave`: one body as a level's save keeps it.

use serde::{Deserialize, Serialize};
use shared::butchery::{BODY_LASTS_SECONDS, CORPSE_LASTS_SECONDS, Corpse, lies_bare};
use shared::protocol::CorpseLook;

/// A body: what is left to butcher in it (nothing in a person's, `Corpse::bare`),
/// how it looks lying there, and when it died. What it holds lies on the
/// level's ground at its place (`look.at`), as a bag hidden while it lies
/// there (combat feedback plan PR 6).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct CorpseSave {
    pub corpse: Corpse,
    pub look: CorpseLook,
    /// When it died, in seconds since 1970: one caught in a snare is alive
    /// until then (`caught.rs`).
    pub died: u64,
    /// Caught in a snare: when the snare goes, and it with it, in seconds since
    /// 1970. `None` for anyone who died otherwise.
    #[serde(default)]
    pub snared_until: Option<u64>,
}

impl CorpseSave {
    /// Whether it has gone by `now` (seconds since 1970), `loot` saying
    /// whether anything still lies at its place: emptied of both parts and
    /// loot; with nothing to butcher, once it has lain `BODY_LASTS_SECONDS`
    /// (what it held then shows as a bag); else once it has lain its hour. A
    /// void creature's, always empty, and an animal's that never had parts lie
    /// `BODY_LASTS_SECONDS`. One in a snare stays as long as the snare (owner),
    /// unless butchered to nothing first.
    pub(crate) fn gone(&self, now: u64, loot: bool) -> bool {
        if let Some(until) = self.snared_until
            && (!self.corpse.is_empty() || lies_bare(self.look.kind))
        {
            return now >= until;
        }
        let lain = now.saturating_sub(self.died);
        if self.look.void || lies_bare(self.look.kind) {
            return lain >= BODY_LASTS_SECONDS;
        }
        match self.corpse.is_empty() {
            true => !loot || lain >= BODY_LASTS_SECONDS,
            false => lain >= CORPSE_LASTS_SECONDS,
        }
    }

    /// Whether it is still alive at `now` (seconds since 1970), in a snare.
    pub(crate) fn is_alive(&self, now: u64) -> bool {
        now < self.died
    }

    /// Killed at `now`, if a snare still held it alive.
    pub(crate) fn kill(&mut self, now: u64) {
        self.died = self.died.min(now);
    }

    /// How long it has spoiled by `now`, in seconds: a snared one since it
    /// died; others lie too short a time to count.
    pub(crate) fn spoiled_for(&self, now: u64) -> u32 {
        let dead = now.saturating_sub(self.died);
        self.snared_until
            .map_or(0, |_| u32::try_from(dead).unwrap_or(u32::MAX))
    }

    /// Whether anything lies at its place on this ground: never a void
    /// creature's, which holds nothing (a bag there is only a bag).
    pub(crate) fn holds(&self, ground: &crate::storage::SpotMap<Vec<shared::item::Item>>) -> bool {
        let here = ground.get(&self.look.at);
        !self.look.void && here.is_some_and(|items| !items.is_empty())
    }
}
