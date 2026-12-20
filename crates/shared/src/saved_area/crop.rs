//! A level written down cut to a rectangle of its cells: how a square of the
//! wilderness is taken from the larger window it was made in (saved areas
//! plan PR 3).

use std::collections::BTreeMap;

use super::SavedLevel;
use super::heights::heights_text;
use crate::relief::Relief;
use crate::site::Rect;

impl SavedLevel {
    /// Only what lies in `bounds` (cells of this level): the cells and rooms
    /// there, furniture and decor wholly inside, plants, trees, doors and the
    /// stairs there, and buildings, fields and walls reaching into it (kept
    /// whole, for their looks). `relief` gives the heights, over `bounds`.
    /// `bounds` lies within the level's own. Things and mobs are not cut: the server gives the square its own.
    pub fn cropped(&self, bounds: (i64, i64, i64, i64), relief: Option<&Relief>) -> Self {
        let (min_x, min_y, width, height) = bounds;
        let inside = |&(x, y): &(i64, i64)| {
            (min_x..min_x + width).contains(&x) && (min_y..min_y + height).contains(&y)
        };
        let reaches = |rect: &Rect| {
            rect.x < min_x + width
                && rect.x + rect.width > min_x
                && rect.y < min_y + height
                && rect.y + rect.height > min_y
        };
        Self {
            bounds,
            legend: self.legend.clone(),
            cells: self.cropped_cells(bounds),
            rooms: self.cropped_rooms(bounds),
            heights: relief.map(heights_text),
            natural_walls: self.natural_walls,
            stairs: (self.stairs.iter())
                .filter(|s| inside(&(s.x, s.y)))
                .copied()
                .collect(),
            entrance: self.entrance.filter(inside),
            buildings: (self.buildings.iter())
                .filter(|b| b.look.rects.iter().any(reaches))
                .cloned()
                .collect(),
            fields: (self.fields.iter())
                .filter(|f| reaches(&f.rect))
                .cloned()
                .collect(),
            walls: (self.walls.iter())
                .filter(|w| reaches(&w.rect))
                .cloned()
                .collect(),
            swings: map_inside(&self.swings, &inside),
            locked: self.locked.iter().copied().filter(inside).collect(),
            furniture: (self.furniture.iter())
                .filter(|p| p.cells().all(|c| inside(&c)))
                .copied()
                .collect(),
            decor: (self.decor.iter())
                .filter(|d| d.cells().iter().all(inside))
                .copied()
                .collect(),
            herbs: map_inside(&self.herbs, &inside),
            fruit: map_inside(&self.fruit, &inside),
            vegetables: map_inside(&self.vegetables, &inside),
            fungi: map_inside(&self.fungi, &inside),
            tree_kinds: map_inside(&self.tree_kinds, &inside),
            felled: map_inside(&self.felled, &inside),
            things: Default::default(),
            mobs: Vec::new(),
        }
    }

    /// The rows of letters in `bounds`.
    fn cropped_cells(&self, (min_x, min_y, width, height): (i64, i64, i64, i64)) -> Vec<String> {
        let (own_x, own_y, _, _) = self.bounds;
        let (skip, take) = ((min_x - own_x).max(0) as usize, width as usize);
        let first = (min_y - own_y).max(0) as usize;
        (self.cells.iter().skip(first).take(height as usize))
            .map(|row| row.chars().skip(skip).take(take).collect())
            .collect()
    }

    /// The rooms' runs cut to `bounds`.
    fn cropped_rooms(
        &self,
        (min_x, min_y, width, height): (i64, i64, i64, i64),
    ) -> BTreeMap<u16, Vec<(i64, i64, i64)>> {
        let mut rooms = BTreeMap::new();
        for (&room, runs) in &self.rooms {
            let cut: Vec<_> = (runs.iter())
                .filter(|&&(_, y, _)| (min_y..min_y + height).contains(&y))
                .filter_map(|&(x, y, length)| {
                    let (from, to) = (x.max(min_x), (x + length).min(min_x + width));
                    (from < to).then_some((from, y, to - from))
                })
                .collect();
            if !cut.is_empty() {
                rooms.insert(room, cut);
            }
        }
        rooms
    }
}

/// The entries of `map` whose cells are `inside`.
fn map_inside<V: Clone>(
    map: &BTreeMap<(i64, i64), V>,
    inside: &impl Fn(&(i64, i64)) -> bool,
) -> BTreeMap<(i64, i64), V> {
    (map.iter())
        .filter(|(at, _)| inside(at))
        .map(|(&at, value)| (at, value.clone()))
        .collect()
}
