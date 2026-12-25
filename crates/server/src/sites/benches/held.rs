//! Furniture with places in general (`shared::furniture::Held`, tavern
//! furniture plan PR 1): crafting benches' tools, cask racks' casks and wine
//! and spirit racks' bottles (PR 2), bar counters' vessels (PR 3), kept by
//! the piece's cell in the level's save (`LevelSave::benches`, `racks`,
//! `bottle_racks`, `bars`; fireplaces' kindling and fire (PR 4) `fireplaces`;
//! chests' and wardrobes' insides (PR 7) `stores`),
//! put on and taken off through the same messages (`connections/bench.rs`).

use shared::bar::{BarCounter, BarVessels};
use shared::bottle_rack::{BottleRack, RackBottles};
use shared::chest::{Storage, Stored};
use shared::fireplace::{Fireplace, Fireside};
use shared::furniture::{Held, Holder, Piece};
use shared::item::Item;
use shared::spot::Spot;

use super::{BenchKey, settle_storage};
use crate::ServerWorld;
use crate::sites::Visit;

/// A piece with places on a visit's level: the piece, what it is and where
/// what lies on it is kept.
#[derive(Clone, Copy, Debug)]
pub(crate) struct HeldHere {
    pub(crate) piece: Piece,
    pub(crate) holder: Holder,
    pub(crate) key: BenchKey,
}

impl Visit {
    /// The piece with places standing on the floor and covering `(x, y)` on
    /// the level, if any, whatever stands on it.
    pub(crate) fn held_at(&self, x: i64, y: i64) -> Option<HeldHere> {
        self.held_by(self.level.level.furniture_at(x, y)?)
    }

    /// The piece with places standing on furniture there (a spirit rack on a
    /// table or a bar counter), if any.
    pub(crate) fn held_on_top_at(&self, x: i64, y: i64) -> Option<HeldHere> {
        self.held_by(self.level.level.furniture_on_top_at(x, y)?)
    }

    /// `piece`, one on the level, if it has places.
    pub(crate) fn held_by(&self, piece: &Piece) -> Option<HeldHere> {
        let holder = Holder::of(piece.furniture)?;
        let key = self.plant_key(piece.at.0, piece.at.1);
        Some(HeldHere {
            piece: *piece,
            holder,
            key,
        })
    }

    /// The drink storage a bar counter `bar` pours from: every piece with
    /// places in its room that stores drink (`shared::bar::room_storage`).
    pub(crate) fn bar_storage(&self, bar: &Piece) -> Vec<HeldHere> {
        let pieces = shared::bar::room_storage(&self.level.level, bar);
        (pieces.iter())
            .filter_map(|piece| self.held_by(piece))
            .collect()
    }
}

impl HeldHere {
    /// Whether someone standing at `at` can reach it to put things on or
    /// take them off: any of its cells' middles nearer than
    /// `potion::COLLECT_REACH`, which is as near as anyone comes to it from
    /// the far side of a wall. The client's panel goes by the same.
    pub(crate) fn in_reach(&self, at: Spot) -> bool {
        let reach = u128::from(shared::potion::COLLECT_REACH).pow(2);
        (self.piece.cells()).any(|cell| at.distance_squared(Spot::middle_of(cell)) < reach)
    }
}

/// Real time now, in Unix seconds, as things on the ground go by.
fn unix_now() -> u64 {
    crate::quests::unix_now().max(0) as u64
}

/// `item` put on or in a piece with places: food left in storage rests as on
/// the ground, yeast weakens as there, casks and sealed bottles go by world
/// time (tools have no clocks).
pub(crate) fn lay_down_held(item: &mut Item) {
    let now = unix_now();
    item.lay_yeast_down(now);
    item.lay_food_down(now);
    item.lay_decay_down(now);
    item.lay_casks_down(now);
}

/// `item` taken off or out of one at `celsius`: its time lying there counted
/// (a cask's last seconds as on the ground), its clocks carried from now.
pub(crate) fn take_up_held(item: &mut Item, celsius: i32) {
    let now = unix_now();
    item.age_yeast(0, now);
    item.rest_food(0, now, celsius);
    item.decay(0, now, celsius);
    let _ = item.age_casks(0, now);
}

/// What lies on the piece kept at `key`, settled to now: a bench's food in
/// storage rested at `celsius` (`settle_storage`), a rack's casks aged by
/// world time (`RackCasks::settle`), kept so without telling anyone (what
/// changes is sent with it). Nothing if nothing was ever put there, or what
/// was kept is for another piece.
pub(crate) fn settle_held(
    world: &mut ServerWorld,
    key: BenchKey,
    holder: Holder,
    celsius: i32,
) -> Held {
    let rack = match holder {
        Holder::Bench(craft) => return Held::Bench(settle_storage(world, key, craft, celsius)),
        Holder::Casks(rack) => rack,
        Holder::Bottles(rack) => return settle_bottles(world, key, rack),
        Holder::Bar(counter) => return settle_bar(world, key, counter),
        Holder::Fire(fireplace) => return Held::Fire(fireside(world, key, fireplace)),
        Holder::Store(storage) => return Held::Store(settle_stored(world, key, storage, celsius)),
    };
    let (id, index, at) = key;
    let level = world.site(id).levels.get(&index);
    let kept = (level.and_then(|level| level.racks.get(&at))).filter(|casks| casks.rack == rack);
    let Some(mut casks) = kept.cloned() else {
        return Held::new(holder);
    };
    if casks.settle(unix_now()) {
        let saved = world.site_mut(id).levels.entry(index).or_default();
        saved.racks.insert(at, casks.clone());
    }
    Held::Casks(casks)
}

/// What lies on the bottle rack kept at `key`, settled to now as a cask
/// rack's (`settle_held`).
fn settle_bottles(world: &mut ServerWorld, key: BenchKey, rack: BottleRack) -> Held {
    let (id, index, at) = key;
    let level = world.site(id).levels.get(&index);
    let kept = level.and_then(|level| level.bottle_racks.get(&at));
    let Some(mut bottles) = kept.filter(|bottles| bottles.rack == rack).cloned() else {
        return Held::Bottles(RackBottles::new(rack));
    };
    if bottles.settle(unix_now()) {
        let saved = world.site_mut(id).levels.entry(index).or_default();
        saved.bottle_racks.insert(at, bottles.clone());
    }
    Held::Bottles(bottles)
}

/// What lies on the bar counter kept at `key`, settled to now as a rack's.
fn settle_bar(world: &mut ServerWorld, key: BenchKey, counter: BarCounter) -> Held {
    let (id, index, at) = key;
    let level = world.site(id).levels.get(&index);
    let kept = level.and_then(|level| level.bars.get(&at));
    let Some(mut vessels) = kept.filter(|vessels| vessels.counter == counter).cloned() else {
        return Held::Bar(BarVessels::new(counter));
    };
    if vessels.settle(unix_now()) {
        let saved = world.site_mut(id).levels.entry(index).or_default();
        saved.bars.insert(at, vessels.clone());
    }
    Held::Bar(vessels)
}

/// What lies at the fireplace kept at `key` (its basket's kindling and its
/// fire, which burns by the server's clock: nothing to settle), empty and
/// unlit if nothing was ever kept there.
pub(crate) fn fireside(world: &mut ServerWorld, key: BenchKey, fireplace: Fireplace) -> Fireside {
    let (id, index, at) = key;
    let level = world.site(id).levels.get(&index);
    (level.and_then(|level| level.fireplaces.get(&at)))
        .filter(|kept| kept.fireplace == fireplace)
        .cloned()
        .unwrap_or_else(|| Fireside::new(fireplace))
}

/// What lies in the chest or wardrobe kept at `key`, its yeast aged and its
/// food rested to now at `celsius` as a Range's storage (`settle_storage`);
/// empty if nothing was
/// ever kept there.
fn settle_stored(world: &mut ServerWorld, key: BenchKey, storage: Storage, celsius: i32) -> Stored {
    let (id, index, at) = key;
    let level = world.site(id).levels.get(&index);
    let kept = level.and_then(|level| level.stores.get(&at));
    let Some(mut stored) = kept.filter(|stored| stored.storage == storage).cloned() else {
        return Stored::new(storage);
    };
    let now = unix_now();
    let mut changed = false;
    let mut rotted = Vec::new();
    for item in stored.items_mut() {
        // Yeast put there before its clock ran in chests starts it now.
        changed |= item.lay_yeast_down(now);
        changed |= item.settle_lying_yeast(now).seen();
        changed |= item.settle_lying_food(now, celsius).seen();
        let decayed = item.settle_lying_decay(now, celsius);
        changed |= decayed.seen();
        rotted.extend(decayed.rotted_items());
    }
    // A rotten one off a stack stays in the chest if there is room, else
    // falls by it.
    let fallen: Vec<_> = (rotted.into_iter())
        .filter_map(|item| stored.put(item.clone()).err().map(|_| item))
        .collect();
    super::rotted_by(world, key, fallen);
    if changed {
        let saved = world.site_mut(id).levels.entry(index).or_default();
        saved.stores.insert(at, stored.clone());
    }
    stored
}

/// Keeps what lies on the piece at `key` and has it sent to everyone who has
/// the piece.
pub(crate) fn keep_held(world: &mut ServerWorld, key: BenchKey, held: Held) {
    let (id, index, at) = key;
    let saved = world.site_mut(id).levels.entry(index).or_default();
    match held {
        Held::Bench(tools) => drop(saved.benches.insert(at, tools)),
        Held::Casks(casks) => drop(saved.racks.insert(at, casks)),
        Held::Bottles(bottles) => drop(saved.bottle_racks.insert(at, bottles)),
        Held::Bar(vessels) => drop(saved.bars.insert(at, vessels)),
        Held::Fire(fireside) => drop(saved.fireplaces.insert(at, fireside)),
        Held::Store(stored) => drop(saved.stores.insert(at, stored)),
    }
    world.bench_changes.push(key);
}
