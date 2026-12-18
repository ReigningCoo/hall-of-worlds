//! Things on furniture moving into the room had (`gather_own_room`): every
//! piece with places kept anywhere but the room's own emptied, and what it
//! held put away in the room's wardrobes (what they take) and chests.

use std::collections::BTreeMap;

use shared::chest::{Storage, Stored};
use shared::furniture::{Holder, Piece};
use shared::item::Item;

use crate::storage::LevelSave;

/// Takes everything off the pieces with places kept in `save` but those
/// among `staying` (the room's own and those put down in it): their things,
/// oldest kept first.
pub(super) fn empty_others(save: &mut LevelSave, staying: &[Piece]) -> Vec<Item> {
    let holders: Vec<(i64, i64)> = (staying.iter())
        .filter(|piece| Holder::of(piece.furniture).is_some())
        .map(|piece| piece.at)
        .collect();
    let holders = &holders[..];
    let mut items = Vec::new();
    let mut away = |map_items: Vec<Item>| items.extend(map_items);
    away(take_away(&mut save.stores, holders, |v| {
        v.items().cloned().collect()
    }));
    away(mismatched(save, staying));
    away(take_away(&mut save.benches, holders, |v| {
        v.items().cloned().collect()
    }));
    away(take_away(&mut save.racks, holders, |v| {
        v.items().cloned().collect()
    }));
    away(take_away(&mut save.bottle_racks, holders, |v| {
        v.items().cloned().collect()
    }));
    away(take_away(&mut save.bars, holders, |v| {
        v.items().cloned().collect()
    }));
    away(take_away(&mut save.fireplaces, holders, |v| {
        v.items().cloned().collect()
    }));
    items
}

/// Takes the entries of `map` at cells not in `holders` out of it: what
/// they held.
fn take_away<V>(
    map: &mut BTreeMap<(i64, i64), V>,
    holders: &[(i64, i64)],
    items: impl Fn(&V) -> Vec<Item>,
) -> Vec<Item> {
    let away: Vec<(i64, i64)> = (map.keys())
        .filter(|at| !holders.contains(at))
        .copied()
        .collect();
    (away.into_iter())
        .filter_map(|at| map.remove(&at))
        .flat_map(|held| items(&held))
        .collect()
}

/// Takes out what is kept at the cell of a chest or wardrobe among
/// `staying` for another kind than stands there now (a layout moved): its
/// things.
fn mismatched(save: &mut LevelSave, staying: &[Piece]) -> Vec<Item> {
    let storage_at = |at: (i64, i64)| {
        let piece = staying.iter().find(|piece| piece.at == at)?;
        match Holder::of(piece.furniture)? {
            Holder::Store(storage) => Some(storage),
            _ => None,
        }
    };
    let wrong: Vec<(i64, i64)> = (save.stores.iter())
        .filter(|(at, stored)| storage_at(**at).is_some_and(|kind| kind != stored.storage))
        .map(|(&at, _)| at)
        .collect();
    (wrong.into_iter())
        .filter_map(|at| save.stores.remove(&at))
        .flat_map(|stored| stored.items.into_iter().map(|placed| placed.item))
        .collect()
}

/// Puts `items` away in the wardrobes and chests among `staying` (a
/// wardrobe first for what it takes, then chests, each north to south):
/// what didn't fit.
pub(super) fn into_room(save: &mut LevelSave, staying: &[Piece], items: Vec<Item>) -> Vec<Item> {
    let mut stores: Vec<((i64, i64), Storage)> = (staying.iter())
        .filter_map(|piece| match Holder::of(piece.furniture)? {
            Holder::Store(storage) => Some((piece.at, storage)),
            _ => None,
        })
        .collect();
    let wardrobe_first = |storage: &Storage| !matches!(storage, Storage::Wardrobe(_));
    stores.sort_by_key(|&((x, y), storage)| (wardrobe_first(&storage), y, x));
    let mut opened: Vec<((i64, i64), Stored)> = (stores.into_iter())
        .map(|(at, storage)| {
            let kept = save
                .stores
                .remove(&at)
                .filter(|kept| kept.storage == storage);
            (at, kept.unwrap_or_else(|| Stored::new(storage)))
        })
        .collect();
    let mut left = Vec::new();
    for item in items {
        let mut item = Some(item);
        for (_, stored) in opened.iter_mut() {
            let Some(one) = item.take() else { break };
            if stored.put(one.clone()).is_err() {
                item = Some(one);
            }
        }
        left.extend(item);
    }
    for (at, stored) in opened {
        if !stored.items.is_empty() {
            save.stores.insert(at, stored);
        }
    }
    left
}
