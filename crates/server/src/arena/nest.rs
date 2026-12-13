//! Where a scene's mobs and bots stand on the field, by its layout
//! (`scenario::Layout`): in lines facing each other, or a hive's queen on the
//! east edge with her members round her, and for a walk past the hive a
//! group of it out on the field and the bots' road from north to south.

use super::field::Field;
use super::scenario::{Layout, Scenario};

/// How far from the west edge a group out on the field stands, and the
/// walkers' road (two cells further).
const OUT: i64 = 4;
const ROAD: i64 = OUT + 2;

/// Where each of the scene's mobs stands, in its groups' order.
pub(super) fn mob_cells(scenario: &Scenario, field: Field) -> Vec<(i64, i64)> {
    let all: usize = scenario.mobs.iter().map(|group| group.count).sum();
    if scenario.layout == Layout::Lines {
        return (0..all).map(|n| field.place(true, n, all)).collect();
    }
    let middle = field.y + field.side / 2;
    let queen = (field.x + field.side - 3, middle);
    let mut round = round(queen, field);
    let mut out = (0..).map(|k| (field.x + OUT, middle + k));
    let mut cells = Vec::new();
    for group in &scenario.mobs {
        for _ in 0..group.count {
            let cell = match group.hive {
                Some(hive) if hive.out => out.next(),
                Some(hive) if hive.caste == shared::behaviour::Caste::Queen => Some(queen),
                _ => round.next(),
            };
            cells.extend(cell);
        }
    }
    cells
}

/// The cells round `queen` on `field`, nearest first, in a fixed order.
fn round(queen: (i64, i64), field: Field) -> impl Iterator<Item = (i64, i64)> {
    let mut cells: Vec<(i64, (i64, i64))> = (-3i64..=3)
        .flat_map(|dx| (-3i64..=3).map(move |dy| (dx, dy)))
        .filter(|&(dx, dy)| (dx, dy) != (0, 0))
        .map(|(dx, dy)| (dx.abs().max(dy.abs()), (queen.0 + dx, queen.1 + dy)))
        .filter(|&(_, (x, y))| x < field.x + field.side && y >= field.y && y < field.y + field.side)
        .collect();
    cells.sort();
    cells.into_iter().map(|(_, cell)| cell)
}

/// Where the `n`th of `of` bots starts, and where it walks to if it walks.
pub(super) fn bot_cells(
    scenario: &Scenario,
    field: Field,
    n: usize,
    of: usize,
) -> ((i64, i64), Option<(i64, i64)>) {
    match scenario.layout {
        Layout::Passing => {
            let x = field.x + ROAD + n as i64;
            ((x, field.y + 1), Some((x, field.y + field.side - 2)))
        }
        _ => (field.place(false, n, of), None),
    }
}

#[cfg(test)]
mod tests;
