//! Each tick, a client's pets on their level doing their tricks (companions
//! plan PR 9, `entities::companion`'s `tricks.rs` and `sniff.rs`): coins
//! fetched handed over beside them (into what they carry, else at their
//! feet); a scout back telling what it saw, its trick then done; once a
//! second a pet sniffing about finding traps and secret doors near it for
//! its owner, as their own searching would, and telling of a creature out of
//! their sight.

use shared::companion::{CompanionNews, TrickReport};
use shared::energy::ACTION_TICKS_PER_SECOND;
use shared::id::Id;
use shared::protocol::ServerMessage;
use shared::trap::Look;

use super::tell::tell_changed;
use crate::connections::Client;
use crate::ids::new_id;
use crate::storage::SiteId;
use crate::{ServerWorld, sites};

/// Runs the tricks of the client's companions `placed` on their level
/// (`place`) this tick.
pub(super) fn do_tricks(
    client: &mut Client,
    world: &mut ServerWorld,
    placed: &[(Id, (SiteId, u32))],
    tick: u64,
) {
    let owner_at = client.visit.as_ref().map(|visit| visit.position());
    let second = tick / ACTION_TICKS_PER_SECOND as u64;
    let new_second = second > client.companions.sniffed_to;
    client.companions.sniffed_to = second;
    for &(id, place) in placed {
        let news = world.companion_tricks(place, id, owner_at);
        if !news.fetched.is_empty() {
            hand_over(client, world, id, news.fetched);
        }
        if let Some(report) = news.scouted {
            scouted(client, world, id, report);
        }
        if new_second && let Some(sniffed) = world.companion_sniff(place, id, owner_at) {
            sniff(client, world, (id, second), sniffed);
        }
    }
}

/// Coins a pet fetched (or a hireling picked up), given to its owner: what
/// won't fit at their feet.
fn hand_over(client: &mut Client, world: &mut ServerWorld, id: Id, coins: Vec<shared::item::Item>) {
    let copper = (coins.iter())
        .map(|item| u64::from(item.count()) * item.kind.coin_value().unwrap_or(0))
        .sum();
    for item in coins {
        if let Err(item) = client.inventory.give(item, world.stacks, &mut new_id) {
            crate::ground::put_down(client, world, item);
            client.ground_told.again = true;
        }
    }
    client.unsaved = true;
    let tick = world.action_clock.ticks();
    client.update_speed(tick);
    let _ = client.send_inventory();
    report(client, id, TrickReport::Fetched { copper });
    // A hireling's coins count as picked up: its share and others' (PR 12).
    if super::morale::own_hireling(client, id) {
        let _ = super::morale::picked_up(client, world, copper);
    }
}

/// A scout back beside its owner: it tells what it saw, and Scout is done.
fn scouted(client: &mut Client, world: &mut ServerWorld, id: Id, said: TrickReport) {
    let kept = client.companions.kept.iter_mut();
    let Some(kept) = kept
        .map(|kept| &mut kept.save)
        .find(|s| s.companion.id == id)
    else {
        return;
    };
    kept.companion.trick = None;
    let save = kept.clone();
    client.unsaved = true;
    let _ = tell_changed(client, world, &save);
    report(client, id, said);
}

/// A pet sniffing about this second: traps and secret doors near it found
/// for its owner by its nose, and a creature smelled out of their sight.
fn sniff(
    client: &mut Client,
    world: &mut ServerWorld,
    (id, second): (Id, u64),
    sniffed: crate::entities::companion::Sniffed,
) {
    let unfound = sites::unfound_secret_doors_near(client, sniffed.at);
    let chance = shared::search::door_chance_per_mille(true, sniffed.nose, 0);
    let doors: Vec<_> = (unfound.into_iter())
        .filter(|&door| shared::search::finds_door(id, client.map_number(), door, second, chance))
        .collect();
    let mut found = !doors.is_empty() && sites::learn_secret_doors(client, &doors);
    let senses = (sniffed.nose, 0);
    let near = (id, sniffed.at);
    found |= client.look_for_traps_near(
        world,
        (second, client.map_number()),
        Look::Searching,
        senses,
        near,
    );
    if found {
        report(client, id, TrickReport::Found);
    }
    if let Some((kind, way, cells)) = sniffed.smelled {
        report(client, id, TrickReport::Smelled { kind, way, cells });
    }
}

/// Tells the client what its pet has to tell.
fn report(client: &mut Client, who: Id, report: TrickReport) {
    let news = CompanionNews::Report { who, report };
    let _ = client.link.send(&ServerMessage::Companion(news));
}
