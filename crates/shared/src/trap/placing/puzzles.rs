//! Puzzle safeties placed across a site's floors (trap puzzles plan PR 2):
//! some of the complicated traps deeper in crypts, dug dungeons, pyramids,
//! castles, forts and towers (never natural caves) are made safe by 2 or 3
//! parts, perhaps on other floors. Placed one by one, nearest the way in
//! first, each new puzzle's parts reached from the way in with only earlier
//! puzzles solved, so there is always an order to solve them in, never a
//! loop. A trap Levitate passes over doesn't block a part, but at most 5% of
//! parts need that way past. Run once every floor's traps are placed (each
//! floor's by `place_traps`), the same for the same seed. Shares are first
//! guesses.

mod odds;
mod parts;
mod walk;

use std::collections::BTreeSet;

pub use odds::{
    KOBOLD_PUZZLE_PERCENT, LEVITATE_PART_PERCENT, ONE_RIGHT_PERCENT, PUZZLE_FROM_DEPTH,
    PUZZLE_MOST_PERCENT, PUZZLE_PERCENT, PUZZLE_PERCENT_PER_FLOOR, THREE_PARTS_PERCENT,
    TRAPPED_PERCENT, has_puzzles, puzzle_percent,
};
use odds::{levitated_over, may_be_puzzle};
use parts::{Kept, Walls};
use walk::{FloorCell, SiteWalk};

use super::TrapSite;
use crate::dungeon::Level;
use crate::rng::Seed;
use crate::site::Stairs;
use crate::trap::{LEAST_PARTS, PartState, Puzzle, PuzzlePart, Safe, Safety, SafetyKind, SetTrap};

/// A floor of the site as the puzzles need it: its index, cells, stairs,
/// the way in from the world map (the floor entered by), its locked doors,
/// and whether kobolds live on it.
pub struct PuzzleFloor<'a> {
    pub index: u32,
    pub level: &'a Level,
    pub stairs: &'a [Stairs],
    pub entrance: Option<(i64, i64)>,
    pub locked: &'a BTreeSet<(i64, i64)>,
    pub makers: bool,
}

#[derive(Clone, Copy)]
struct Chosen {
    steps: u32,
    slot: usize,
    trap: usize,
    cell: (i64, i64),
    levitated: bool,
}

/// Turns some of `traps` (each floor's, in the order of `floors`) into
/// puzzle traps with their parts, the same for the same seed.
pub fn place_puzzles(
    seed: Seed,
    site: TrapSite,
    floors: &[PuzzleFloor],
    traps: &mut [Vec<SetTrap>],
) {
    assert_eq!(floors.len(), traps.len(), "a list of traps for each floor");
    if !has_puzzles(site) {
        return;
    }
    let seed = seed.derive("trap puzzles");
    let walk = SiteWalk::new(floors);
    let depths = walk.depths(floors.len());
    let open = walk.reach(&BTreeSet::new());
    let mut chosen: Vec<Chosen> = Vec::new();
    for (slot, floor) in floors.iter().enumerate() {
        let Some(depth) = depths[slot] else { continue };
        let percent = puzzle_percent(depth, floor.makers);
        for (index, trap) in traps[slot].iter().enumerate() {
            let (x, y) = trap.at.cell();
            let cell = (i64::from(x), i64::from(y));
            let roll = seed.at(&[i64::from(floor.index), cell.0, cell.1, 0]);
            let Some(&steps) = open.get(&(slot, cell)) else {
                continue;
            };
            if may_be_puzzle(trap) && roll % 100 < percent {
                let levitated = levitated_over(trap);
                chosen.push(Chosen {
                    steps,
                    slot,
                    trap: index,
                    cell,
                    levitated,
                });
            }
        }
    }
    chosen.sort_by_key(|c| (c.steps, floors[c.slot].index, c.cell));
    let mut kept = kept_cells(floors, traps);
    let mut walls = Walls::new();
    let (mut parts_placed, mut levitating) = (0, 0);
    let mut k = 0;
    while k < chosen.len() {
        let c = chosen[k];
        let blocked: BTreeSet<FloorCell> = chosen[k..].iter().map(|o| (o.slot, o.cell)).collect();
        let mut past: BTreeSet<FloorCell> = (chosen[k + 1..].iter())
            .filter(|o| !o.levitated)
            .map(|o| (o.slot, o.cell))
            .collect();
        past.insert((c.slot, c.cell));
        let strict: Vec<FloorCell> = walk.reach(&blocked).into_keys().collect();
        let strict_set: BTreeSet<FloorCell> = strict.iter().copied().collect();
        let extra: Vec<FloorCell> = (walk.reach(&past).into_keys())
            .filter(|at| !strict_set.contains(at))
            .collect();
        let index = i64::from(floors[c.slot].index);
        let roll = |what: i64| seed.at(&[index, c.cell.0, c.cell.1, what]);
        let count: i64 = if roll(1) % 100 < THREE_PARTS_PERCENT {
            3
        } else {
            2
        };
        let (mut here, mut walls_here) = (kept.clone(), walls.clone());
        let (mut parts, mut by_levitating) = (Vec::new(), 0);
        for n in 0..count {
            let r = roll(10 + n);
            let total = (parts_placed + parts.len() + 1) as u64;
            let room =
                (levitating + by_levitating + 1) as u64 * 100 <= LEVITATE_PART_PERCENT * total;
            let levitate = r % 100 < LEVITATE_PART_PERCENT && room && !extra.is_empty();
            let pool = if levitate { &extra } else { &strict };
            let spots = parts::spots(floors, pool, &here, (c.slot, c.cell), r / 100);
            if spots.is_empty() {
                continue;
            }
            let spot = spots[((r / 10_000) % spots.len() as u64) as usize];
            let (kind, at) = parts::part_at(floors, spot, roll(20 + n), &walls_here);
            let wanted = if roll(30 + n) % 2 == 0 {
                PartState::Off
            } else {
                PartState::On
            };
            let now = wanted.flipped();
            let clue_seed = roll(40 + n);
            parts.push(PuzzlePart {
                kind,
                at,
                wanted,
                now,
                clue_seed,
            });
            here.entry(spot.0).or_default().push(spot.1);
            let wall = at.wall.map(|(x, y)| (i64::from(x), i64::from(y)));
            walls_here.extend(wall.map(|wall| (spot.0, wall)));
            by_levitating += usize::from(levitate);
        }
        if parts.len() < LEAST_PARTS {
            // No room for its parts: it stays as it was, blocking nothing.
            chosen.remove(k);
            continue;
        }
        if roll(2) % 100 < ONE_RIGHT_PERCENT {
            let which = (roll(3) % parts.len() as u64) as usize;
            let part = &mut parts[which];
            part.now = part.wanted;
        }
        let parts_len = parts.len();
        let trapped = roll(4) % 100 < TRAPPED_PERCENT;
        let trap = &mut traps[c.slot][c.trap];
        let at = (c.cell.0 as i32, c.cell.1 as i32);
        trap.safety = Some(Safety::new(SafetyKind::Puzzle, at));
        trap.safe = Safe::Armed;
        trap.puzzle = Puzzle::new(parts, trapped);
        parts_placed += parts_len;
        levitating += by_levitating;
        kept = here;
        walls = walls_here;
        k += 1;
    }
}

/// Cells kept clear of parts at first: every trap's cell and safety, the
/// stairs and the way in.
fn kept_cells(floors: &[PuzzleFloor], traps: &[Vec<SetTrap>]) -> Kept {
    let mut kept = Kept::new();
    for (slot, floor) in floors.iter().enumerate() {
        let cells = kept.entry(slot).or_default();
        for trap in &traps[slot] {
            let (x, y) = trap.at.cell();
            cells.push((i64::from(x), i64::from(y)));
            cells.extend(trap.safety.map(|s| (i64::from(s.at.0), i64::from(s.at.1))));
        }
        cells.extend(floor.stairs.iter().map(|s| (s.x, s.y)));
        cells.extend(floor.entrance);
    }
    kept
}

#[cfg(test)]
mod tests;
