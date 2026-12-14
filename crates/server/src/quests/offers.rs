//! What a giver has for a character: one quest at a time (owner) from their
//! chains (the one under way, else the first they may take, else the first
//! they may not yet), their daily, and bounties on bandit camps near by
//! (until cleared); and the marker over each giver's door that follows.

use std::collections::BTreeSet;

use shared::poi::ChunkPos;
use shared::protocol::{Hint, Marker, OfferState};
use shared::quest::{Quest, QuestId, SECONDS_PER_DAY, Slot, daily_givers, utc_day};

use super::needs::{Verdict, judge};
use super::{cache, done_flags};
use crate::ServerWorld;
use crate::connections::Client;

/// Which of a giver's chains a quest is in.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Chain {
    Slot(u8),
    Artifact,
    Other,
}

/// One quest a giver talks about, and where it stands for the character.
pub(crate) struct Offered {
    pub(crate) quest: Quest,
    pub(crate) state: OfferState,
}

/// Everything building `building` of the town in `town` has for `client`'s
/// character at `now` (Unix seconds).
pub(crate) fn giver_offers(
    client: &Client,
    world: &mut ServerWorld,
    town: ChunkPos,
    building: u16,
    now: i64,
) -> Vec<Offered> {
    let Some(found) = cache::town(world, town) else {
        return Vec::new();
    };
    let book = &client.character.quests;
    let mut chained = Vec::new();
    // Each chain (the feeder and the artifact line too) has its first quest
    // not handed in; the giver offers one of them.
    let mut chains_seen = BTreeSet::new();
    // Bounties on bandit camps stand apart, as dailies do.
    let mut bounties = Vec::new();
    for quest in found
        .quests
        .iter()
        .filter(|quest| quest.building == building)
    {
        if matches!(quest.id.slot, Slot::Bounty { .. }) {
            if !book.done.contains_key(&quest.id) {
                bounties.extend(offered(client, world, quest, now));
            }
            continue;
        }
        let chain = match quest.id.slot {
            Slot::Giver { slot, .. } => Chain::Slot(slot),
            Slot::Artifact { .. } => Chain::Artifact,
            _ => Chain::Other,
        };
        if book.done.contains_key(&quest.id) || chains_seen.contains(&chain) {
            continue;
        }
        chains_seen.insert(chain);
        chained.extend(offered(client, world, quest, now));
    }
    let mut offers = one_at_a_time(chained);
    offers.extend(bounties);
    if daily_givers(&found.poi, &found.buildings).contains(&building) {
        offers.extend(daily_offer(client, world, town, building, now));
    }
    offers
}

/// A giver's one quest of their chains (owner): those under way (only one
/// can be, as no other is offered meanwhile), else the first that may be
/// taken, else the first that may not yet.
fn one_at_a_time(offers: Vec<Offered>) -> Vec<Offered> {
    let rank = |offer: &Offered| match offer.state {
        OfferState::Ready | OfferState::Taken => 0,
        OfferState::Available { .. } => 1,
        OfferState::Locked(_) => 2,
    };
    let Some(best) = offers.iter().map(rank).min() else {
        return offers;
    };
    let mut kept: Vec<Offered> = offers.into_iter().filter(|o| rank(o) == best).collect();
    if best > 0 {
        kept.truncate(1);
    }
    kept
}

/// A giver's daily: the one taken, if any; else today's, a day after the last
/// was handed in (owner).
fn daily_offer(
    client: &Client,
    world: &mut ServerWorld,
    town: ChunkPos,
    building: u16,
    now: i64,
) -> Option<Offered> {
    let book = &client.character.quests;
    let taken = book.taken.keys().find(|id| {
        id.town == town && matches!(id.slot, Slot::Daily { building: b, .. } if b == building)
    });
    let quest = match taken {
        Some(&id) => cache::quest(world, id)?,
        None => {
            let last = book.dailies.get(&(town, building)).map(|daily| daily.last);
            if last.is_some_and(|last| now - last < SECONDS_PER_DAY) {
                return None;
            }
            (*cache::daily(world, town, building, utc_day(now))?).clone()
        }
    };
    offered(client, world, &quest, now)
}

/// Where one quest stands for the character, if they are told of it at all.
fn offered(client: &Client, world: &ServerWorld, quest: &Quest, now: i64) -> Option<Offered> {
    let book = &client.character.quests;
    // The reward as it will be paid: an artifact for the set item once found.
    let quest = &super::prize::as_seen(book, quest.clone());
    let state = if let Some(progress) = book.taken.get(&quest.id) {
        match quest.ready_to_turn_in(&done_flags(quest, &progress.counts)) {
            true => OfferState::Ready,
            false => OfferState::Taken,
        }
    } else {
        if !book.may_retake(&quest.id, now) {
            return None;
        }
        // A camp cleared is offered no more: only one clearing counts.
        if let Slot::Bounty { camp } = quest.id.slot
            && super::camps::is_cleared(world, camp)
        {
            return None;
        }
        let ahead = super::ahead::ahead_of(book, quest.id);
        match judge(quest, client, world) {
            Verdict::Hidden => return None,
            Verdict::Missing(mut hints) => {
                // The giver knows, whether or not they can give it yet.
                hints.extend(ahead.map(Hint::Ahead));
                OfferState::Locked(hints)
            }
            Verdict::Met => OfferState::Available {
                story: Box::new(quest.story.clone()),
                reward: quest.reward.clone(),
                ahead,
                heard: super::needs::heard(quest, world),
            },
        }
    };
    Some(Offered {
        quest: quest.clone(),
        state,
    })
}

/// Whether `id` is on offer to the character from its giver now.
pub(crate) fn on_offer(
    client: &Client,
    world: &mut ServerWorld,
    id: QuestId,
    building: u16,
    now: i64,
) -> Option<Quest> {
    let offers = giver_offers(client, world, id.town, building, now);
    (offers.into_iter())
        .find(|offer| offer.quest.id == id && matches!(offer.state, OfferState::Available { .. }))
        .map(|offer| offer.quest)
}

/// The marker over each giver's door in a town that has one, by the owner's
/// order: "?" to hand in, a grey "?" for one under way, "!" on offer, then a
/// grey "!".
pub(crate) fn town_markers(
    client: &Client,
    world: &mut ServerWorld,
    town: ChunkPos,
    now: i64,
) -> Vec<(u16, Marker)> {
    let Some(found) = cache::town(world, town) else {
        return Vec::new();
    };
    let mut buildings: Vec<u16> = found.quests.iter().map(|quest| quest.building).collect();
    buildings.extend(daily_givers(&found.poi, &found.buildings));
    buildings.sort_unstable();
    buildings.dedup();
    let mut markers = Vec::new();
    for building in buildings {
        let offers = giver_offers(client, world, town, building, now);
        if let Some(marker) = offers.iter().map(marker_of).min_by_key(|m| m.0) {
            markers.push((building, marker.1));
        }
    }
    markers
}

/// The marker one quest would give its giver's door, with its rank (lowest
/// shows).
fn marker_of(offer: &Offered) -> (u8, Marker) {
    match offer.state {
        OfferState::Ready => (0, Marker::Ready(offer.quest.kind)),
        OfferState::Taken => (1, Marker::Taken),
        OfferState::Available { .. } => (2, Marker::Available(offer.quest.kind)),
        OfferState::Locked(_) => (3, Marker::Locked),
    }
}
