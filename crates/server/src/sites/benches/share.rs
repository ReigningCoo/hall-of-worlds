//! Telling players what lies on furniture with places (benches' tools, cask
//! racks' casks, fireplaces' kindling): a piece's once the player has seen it
//! (cells are sent before that, as what walls stand beside and what is near
//! sight), and again when it changes, or when a hearth or fireplace goes out or is lit. Food in a Range's storage and casks on a rack are
//! settled to now as they are told (`settle_held`).

use shared::furniture::{Holder, Piece};
use shared::protocol::{BenchNews, SeenBench, ServerMessage, level_chunk};

use super::{BenchKey, bench_tools, fireside, settle_held};
use crate::ServerWorld;
use crate::connections::Client;
use crate::sites::Visit;
use crate::sites::campfires::fire_now;
use crate::storage::CellMasks;

/// Every tick: sends each player what lies on every piece with places on
/// their level that they have seen and haven't been told of, and on those that
/// changed this tick.
pub(crate) fn share_benches(clients: &mut [Client], world: &mut ServerWorld) {
    let changes: Vec<BenchKey> = std::mem::take(&mut world.bench_changes);
    let now = fire_now(world);
    for client in clients.iter_mut() {
        let celsius = world.habitat_at(client.world_position()).celsius;
        let Some(visit) = &mut client.visit else {
            continue;
        };
        let memory =
            (client.character.memory.get(&visit.id)).and_then(|levels| levels.get(&visit.index));
        // The client lets go of cells the wilderness's window moves off.
        let kept: Vec<_> = (visit.benches_sent.iter())
            .map(|(&place, &lit)| (place, lit))
            .filter(|&((at, _), _)| visit.was_sent(at))
            .collect();
        visit.benches_sent = kept.into_iter().collect();
        let mut seen = Vec::new();
        let level = &visit.level.level;
        let pieces = level.furniture().chain(level.furniture_on_top());
        let pieces: Vec<Piece> = (pieces.filter(|p| Holder::of(p.furniture).is_some()))
            .filter(|piece| visit.was_sent(piece.at))
            .copied()
            .collect();
        for piece in pieces {
            let place = (piece.at, piece.furniture.stands_on_furniture());
            let told = visit.benches_sent.get(&place).copied();
            if told.is_none() && !has_seen(visit, memory, &piece) {
                continue;
            }
            let Some(bench) = visit.held_by(&piece) else {
                continue;
            };
            let lit = match bench.holder {
                Holder::Bench(craft) => {
                    craft.is_fired() && bench_tools(world, bench.key, craft).is_lit(now)
                }
                Holder::Fire(fireplace) => fireside(world, bench.key, fireplace).is_lit(now),
                Holder::Casks(_) | Holder::Bottles(_) | Holder::Bar(_) | Holder::Store(_) => false,
            };
            if told != Some(lit) || changes.contains(&bench.key) {
                seen.push((place, bench));
            }
        }
        if seen.is_empty() {
            continue;
        }
        let mut told = Vec::with_capacity(seen.len());
        for ((at, on_top), bench) in seen {
            let mut held = settle_held(world, bench.key, bench.holder, celsius);
            held.hide_secrets();
            let lit = held.is_lit(now);
            visit.benches_sent.insert((at, on_top), lit);
            told.push(SeenBench {
                at,
                on_top,
                held,
                lit,
            });
        }
        // Gone: noticed when its messages are next read.
        let _ = client
            .link
            .send(&ServerMessage::Bench(BenchNews::Tools(told)));
    }
}

/// Whether the player has seen any of `piece`: a cell of it is among those they
/// remember of the level, or in sight now (a town's cells aren't remembered,
/// being known from the start).
fn has_seen(visit: &mut Visit, memory: Option<&CellMasks>, piece: &Piece) -> bool {
    let remembered = |visit: &Visit, (x, y): (i64, i64)| {
        let (chunk, bit) = level_chunk(visit.kept_at(x), y);
        (memory.and_then(|memory| memory.get(&chunk))).is_some_and(|mask| mask & (1 << bit) != 0)
    };
    (piece.cells()).any(|(x, y)| remembered(visit, (x, y)) || visit.can_see(x, y))
}
