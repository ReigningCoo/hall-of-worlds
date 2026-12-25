//! What a menu of choices opened on the level is about, beyond the ground
//! (FAB menu plan PR 3): a building's door, a door in a wall, a piece of
//! furniture with places, a plant, a tree, stairs, a gate, a way into the
//! inn, a known safety; and the ground's own water, fire and traps. Found by
//! the same rays clicks and the hover box use, as categories
//! (`common::FabCategory`) and a part (`common::FabPart`) for the modules
//! that act on them.

use bevy::prelude::*;
use shared::chest::Storage;
use shared::dungeon::{Cell, Level};
use shared::furniture::Holder;
use shared::potion::holds_water;

use super::super::Shown;
use super::super::bench_picking::{astrolabe_clicked, bench_clicked};
use super::super::fruit_picking::fruit_clicked;
use super::super::gate_picking::gate_clicked;
use super::super::ground_hit::Ground;
use super::super::inn_way_click::inn_way_front;
use super::super::picking::door_clicked;
use super::super::tree_picking::tree_clicked;
use crate::common::{CurrentDungeon, FabCategories, FabCategory as C, FabPart};
use crate::traps::KnownTraps;

/// What was found at the point that isn't just ground.
#[derive(Default, Debug, PartialEq)]
pub(super) struct Found {
    pub(super) cell: Option<(i64, i64)>,
    pub(super) part: FabPart,
    pub(super) categories: FabCategories,
    /// What to call it if nothing else names it (a gate, a way in).
    pub(super) name: Option<&'static str>,
}

impl Found {
    fn at(&mut self, cell: (i64, i64), part: FabPart, categories: &[C]) {
        self.cell.get_or_insert(cell);
        if self.part == FabPart::None {
            self.part = part;
        }
        for &category in categories {
            self.categories.add(category);
        }
    }
}

/// Everything the ray falls on that a menu can be about, topmost first as a
/// click takes it; `cell` is the ground cell under the point, if there is one.
pub(super) fn place_at(
    ray: Ray3d,
    (dungeon, shown, known): (&CurrentDungeon, &Shown, &KnownTraps),
    ground: Ground,
    cell: Option<(i64, i64)>,
) -> Found {
    let (level, seen, walls) = (&dungeon.level, &dungeon.remembered, &shown.solid_faces);
    let mut found = Found::default();
    let traps = (known, level, seen);
    if let Some((at, _)) = super::super::traps::picking::safety_clicked(ray, traps, walls, ground) {
        found.at(at, FabPart::None, &[C::Safety]);
    }
    if let Some(id) = door_clicked(ray, &dungeon.buildings, walls, ground)
        && let Some(building) = dungeon.buildings.iter().find(|b| b.id == id)
    {
        found.at(building.door, FabPart::Building(id), &[C::Talks]);
    }
    if let Some(piece) = bench_clicked(ray, level, seen, walls, ground)
        && let Some(holder) = Holder::of(piece.furniture)
    {
        let categories: &[C] = match holder {
            Holder::Fire(_) => &[C::Fire],
            Holder::Store(Storage::Chest(_)) => &[C::Container, C::Trappable],
            Holder::Store(_) => &[C::Container],
            _ => &[C::Bench],
        };
        found.at(piece.at, FabPart::Piece(piece), categories);
    }
    if let Some(piece) = astrolabe_clicked(ray, level, seen, walls, ground) {
        found.at(piece.at, FabPart::Astrolabe, &[C::Bench]);
        found.name.get_or_insert("Astrolabe");
    }
    if let Some(at) = fruit_clicked(ray, level, seen, walls, ground) {
        found.at(at, FabPart::None, &[C::Pickable]);
    }
    if let Some(at) = tree_clicked(ray, level, seen, walls, ground) {
        found.at(at, FabPart::None, &[C::Tree]);
    }
    if let Some(at) = gate_clicked(ray, level, seen, walls, ground) {
        found.at(at, FabPart::Gate, &[C::Way]);
        found.name.get_or_insert("Gate");
    }
    if let Some(front) = inn_way_front(ray, dungeon) {
        found.at(front, FabPart::InnWay(front), &[C::Way]);
        found.name.get_or_insert("Way into The Way Inn");
    }
    if let Some(cell) = cell {
        on_cell(&mut found, dungeon, cell);
    }
    found
}

/// What the cell itself holds: a door in a wall, a plant, stairs.
fn on_cell(found: &mut Found, dungeon: &CurrentDungeon, (x, y): (i64, i64)) {
    let level = &dungeon.level;
    if matches!(level.cell(x, y), Cell::Door | Cell::SecretDoor) {
        found.at((x, y), FabPart::None, &[C::Openable, C::Trappable]);
    }
    let plant = level.herb_at(x, y).is_some()
        || level.fungus_at(x, y).is_some()
        || level.vegetable_at(x, y).is_some()
        || level.fruit_at(x, y).is_some();
    if plant {
        found.at((x, y), FabPart::None, &[C::Pickable]);
    }
    if let Some(stairs) = dungeon.stairs.iter().find(|s| (s.x, s.y) == (x, y)) {
        let up = stairs.direction == shared::site::StairsDirection::Up;
        found.at((x, y), FabPart::Stairs { up }, &[C::Way]);
    }
}

/// What the ground cell itself is for: walking to (as a click walks to the
/// nearest it can), traps where a trap could lie, water, a campfire burning
/// on it.
pub(super) fn ground_categories(level: &Level, (x, y): (i64, i64)) -> FabCategories {
    let mut categories = FabCategories::default();
    let cell = level.cell(x, y);
    categories.add(C::Walkable);
    if cell.is_walkable() {
        categories.add(C::Trappable);
    }
    if holds_water(cell) {
        categories.add(C::Water);
    }
    if level.campfire_at(x, y).is_some() {
        categories.add(C::Fire);
    }
    categories
}

#[cfg(test)]
mod tests;
