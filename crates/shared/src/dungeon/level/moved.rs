//! A level over other bounds: how the client's copy of the wilderness goes
//! along with the server's window.

use std::collections::BTreeMap;

use super::Level;
use crate::decor::DecorSlot;

impl Level {
    /// The same level over `(min_x, min_y, width, height)`: everything on the
    /// cells the two share stays as it was, a piece of furniture or decor
    /// whole if any of its cells does. New cells are wall.
    pub fn moved_to(&self, (min_x, min_y, width, height): (i64, i64, i64, i64)) -> Self {
        // Taken apart, so a new field can't be forgotten here.
        let Self {
            min_x: _,
            min_y: _,
            width: _,
            height: _,
            cells: _,
            rooms: _,
            swings,
            locked,
            furniture,
            furniture_cells,
            blocking_furniture: _,
            on_top,
            on_top_cells,
            decor,
            rug_cells,
            herbs,
            fruit,
            vegetables,
            fungi,
            felled,
            tree_kinds,
            campfires,
            spell_fog,
            outdoor_fog,
            snow_lies,
            natural_walls,
        } = self;
        let inside = |&(x, y): &(i64, i64)| {
            (min_x..min_x + width).contains(&x) && (min_y..min_y + height).contains(&y)
        };
        let mut moved = Self::new(min_x, min_y, width, height);
        for y in min_y..min_y + height {
            for x in min_x..min_x + width {
                moved.set(x, y, self.cell(x, y));
                moved.set_room(x, y, self.room(x, y));
            }
        }
        moved.swings = kept(swings, inside);
        moved.locked = locked.iter().copied().filter(inside).collect();
        moved.furniture = furniture.clone();
        moved
            .furniture
            .retain(|_, piece| piece.cells().any(|cell| inside(&cell)));
        moved.blocking_furniture = (moved.furniture.values())
            .filter(|piece| piece.furniture.blocks_moves())
            .count() as u32;
        moved.furniture_cells = furniture_cells.clone();
        moved
            .furniture_cells
            .retain(|_, at| moved.furniture.contains_key(at));
        moved.on_top = on_top.clone();
        moved
            .on_top
            .retain(|_, piece| piece.cells().any(|cell| inside(&cell)));
        moved.on_top_cells = on_top_cells.clone();
        moved
            .on_top_cells
            .retain(|_, at| moved.on_top.contains_key(at));
        moved.decor = decor.clone();
        moved
            .decor
            .retain(|_, decor| decor.cells().iter().any(inside));
        moved.rug_cells = rug_cells.clone();
        let rugs = &moved.decor;
        moved
            .rug_cells
            .retain(|_, &mut at| rugs.contains_key(&DecorSlot::Floor(at)));
        moved.herbs = kept(herbs, inside);
        moved.fruit = kept(fruit, inside);
        moved.vegetables = kept(vegetables, inside);
        moved.fungi = kept(fungi, inside);
        moved.felled = kept(felled, inside);
        moved.tree_kinds = kept(tree_kinds, inside);
        moved.campfires = kept(campfires, inside);
        moved.spell_fog = kept(spell_fog, inside);
        moved.outdoor_fog = *outdoor_fog;
        moved.snow_lies = *snow_lies;
        moved.natural_walls = *natural_walls;
        moved
    }
}

/// What lies on cells that are `inside`.
fn kept<T: Clone>(
    things: &BTreeMap<(i64, i64), T>,
    inside: impl Fn(&(i64, i64)) -> bool,
) -> BTreeMap<(i64, i64), T> {
    let things = things.iter().filter(|(cell, _)| inside(cell));
    things.map(|(&cell, thing)| (cell, thing.clone())).collect()
}

#[cfg(test)]
mod tests;
