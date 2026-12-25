//! Each tick, a client's pets on their level doing their tricks (companions
//! plan PR 9, `entities::companion`'s `tricks.rs` and `sniff.rs`): coins
//! fetched handed over beside them (what they have no room for kept until
//! they do) or when it is taken off its level (`coins_back`); a scout back
//! telling what it saw, its trick then done; once a second a pet sniffing
//! about finding traps and secret doors near it for its owner, as their own
//! searching would, and telling of a creature out of their sight.

use shared::companion::{CompanionNews, TrickReport};
use shared::energy::ACTION_TICKS_PER_SECOND;
use shared::id::Id;
use shared::item::Item;
use shared::protocol::ServerMessage;
use shared::trap::Look;

use super::tell::tell_changed;
use crate::connections::Client;
use crate::entities::Mob;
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
            let left = hand_over(client, world, id, news.fetched);
            world.keep_fetched(place, id, left);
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
/// they have no room for comes back. Only what went in is told of, and counts
/// for shares.
fn hand_over(client: &mut Client, world: &mut ServerWorld, id: Id, coins: Vec<Item>) -> Vec<Item> {
    let (copper, left) = put_in(client, world, coins);
    handed(client, world, id, copper);
    left
}

/// Puts `coins` into what the client carries: how much copper went in, and
/// what there was no room for.
fn put_in(client: &mut Client, world: &ServerWorld, coins: Vec<Item>) -> (u64, Vec<Item>) {
    let (mut copper, mut left) = (0, Vec::new());
    for item in coins {
        let worth = copper_in(&item);
        match client.inventory.give(item, world.stacks, &mut new_id) {
            Ok(()) => copper += worth,
            Err(item) => left.push(item),
        }
    }
    (copper, left)
}

/// What a stack of coins comes to in copper.
fn copper_in(coins: &Item) -> u64 {
    u64::from(coins.count()) * coins.kind.coin_value().unwrap_or(0)
}

/// `copper` in coins has reached the client from companion `id`: told, and a
/// hireling's counted as picked up, its share and others' (PR 12).
fn handed(client: &mut Client, world: &mut ServerWorld, id: Id, copper: u64) {
    if copper == 0 {
        return;
    }
    client.unsaved = true;
    let tick = world.action_clock.ticks();
    client.update_speed(tick);
    let _ = client.send_inventory();
    report(client, id, TrickReport::Fetched { copper });
    if super::morale::own_hireling(client, id) {
        let _ = super::morale::picked_up(client, world, copper);
    }
}

/// Companion `id` is about to be taken off its level, or let go: the coins it
/// had fetched and not yet handed over reach its owner now, wherever they
/// are, those there is no room for in their receive box.
pub(super) fn coins_back(client: &mut Client, world: &mut ServerWorld, id: Id) {
    let mut coins = world.take_fetched(id);
    let mut kept = client.companions.kept.iter_mut();
    if let Some(kept) = kept.find(|kept| kept.save.companion.id == id) {
        coins.extend(
            kept.held
                .as_mut()
                .map(Mob::take_fetched)
                .unwrap_or_default(),
        );
    }
    if coins.is_empty() {
        return;
    }
    let (copper, left) = put_in(client, world, coins);
    let boxed: u64 = left.iter().map(copper_in).sum();
    let _ = crate::connections::hand_to_receive_box(client, left);
    handed(client, world, id, copper + boxed);
}

/// `coins_back` for all the client's companions: they are leaving this
/// world.
pub(crate) fn all_coins_back(client: &mut Client, world: &mut ServerWorld) {
    let ids: Vec<Id> = client.companions.ids().collect();
    for id in ids {
        coins_back(client, world, id);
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
