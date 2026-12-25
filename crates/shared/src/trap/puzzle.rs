//! Puzzle safeties (trap puzzles plan PR 1): a trap made safe by 2 or 3
//! parts (levers, wheels, floor stones), each On or Off, perhaps on other
//! floors of the site. The trap is safe only while every part is in its
//! wanted state. A trapped puzzle (10% of generated ones) sets its trap off
//! when a flip moves a part away from its wanted state. Each part keeps a
//! clue seed for clues pointing at it later; none are made yet. Where
//! puzzles go is the generator's (PR 2), keeping parts' states the server's
//! (PR 3).

use serde::{Deserialize, Serialize};

use super::{Safe, SafetyKind, SetTrap, WorkRefused};

/// The fewest and most parts a puzzle has.
pub const LEAST_PARTS: usize = 2;
pub const MOST_PARTS: usize = 3;

/// What a part is: a visible thing a player works by hand.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PartKind {
    /// A lever on a wall, up (On) or down (Off).
    Lever,
    /// A wheel on a wall, turned one way or the other.
    Wheel,
    /// A stone in the floor, stepped on to sink (On) or rise (Off).
    FloorStone,
}

/// A part's state.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PartState {
    #[default]
    Off,
    On,
}

impl PartState {
    /// The other state.
    pub const fn flipped(self) -> Self {
        match self {
            Self::Off => Self::On,
            Self::On => Self::Off,
        }
    }
}

/// Where a part is: a level of the trap's site (its index, as the site's
/// levels are counted), a cell, and for a lever or wheel the wall cell it
/// is set in (stood at from `cell`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct PartAt {
    pub level: u32,
    pub cell: (i32, i32),
    pub wall: Option<(i32, i32)>,
}

/// One part of a puzzle.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct PuzzlePart {
    pub kind: PartKind,
    pub at: PartAt,
    /// The state it must be in for the trap to be safe.
    pub wanted: PartState,
    /// The state it is in now, shared by everyone as doors are.
    pub now: PartState,
    /// Seeds a clue pointing at this part's wanted state (later).
    pub clue_seed: u64,
}

impl PuzzlePart {
    /// Whether it is in its wanted state.
    pub fn is_right(&self) -> bool {
        self.now == self.wanted
    }
}

/// A trap's puzzle: its parts in order, and whether a wrong flip sets the
/// trap off.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Puzzle {
    pub parts: Vec<PuzzlePart>,
    /// A flip moving a part away from its wanted state sets the trap off.
    pub trapped: bool,
    /// Whether it has ever been solved: a deed only the first time (owner).
    #[serde(default)]
    pub solved_before: bool,
}

/// What a flip did.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Flip {
    /// The part's state now.
    pub now: PartState,
    /// Every part is right: the trap is safe.
    pub solved: bool,
    /// Solved by this flip for the first time ever.
    pub first: bool,
    /// A trapped puzzle's part moved away from its wanted state: the trap
    /// goes off (on its cell, as if stepped into), the server's to do.
    pub set_off: bool,
}

impl Puzzle {
    /// A puzzle of `parts`, refused unless 2 or 3.
    pub fn new(parts: Vec<PuzzlePart>, trapped: bool) -> Option<Self> {
        (LEAST_PARTS..=MOST_PARTS)
            .contains(&parts.len())
            .then_some(Self {
                parts,
                trapped,
                solved_before: false,
            })
    }

    /// Whether every part is in its wanted state.
    pub fn is_solved(&self) -> bool {
        self.parts.iter().all(PuzzlePart::is_right)
    }

    /// How many parts are in their wanted state.
    pub fn right_count(&self) -> usize {
        self.parts.iter().filter(|part| part.is_right()).count()
    }

    /// The part at `cell` of `level`, stood at or set in its wall.
    pub fn part_at(&self, level: u32, cell: (i32, i32)) -> Option<usize> {
        self.parts.iter().position(|part| {
            part.at.level == level && (part.at.cell == cell || part.at.wall == Some(cell))
        })
    }

    /// Flips part `index` to its other state.
    pub fn flip(&mut self, index: usize) -> Option<Flip> {
        // Older saves have solved ones that don't say so.
        self.solved_before |= self.is_solved();
        let part = self.parts.get_mut(index)?;
        part.now = part.now.flipped();
        let (now, wrong) = (part.now, !part.is_right());
        let solved = self.is_solved();
        let first = solved && !self.solved_before;
        self.solved_before |= solved;
        Some(Flip {
            now,
            solved,
            first,
            set_off: self.trapped && wrong,
        })
    }
}

impl SetTrap {
    /// Flips its puzzle's part `index` (`Work::Flip`), keeping `safe` held
    /// while the puzzle is solved and armed otherwise.
    pub fn flip(&mut self, index: usize) -> Result<Flip, WorkRefused> {
        if self.safety.map(|safety| safety.kind) != Some(SafetyKind::Puzzle) {
            return Err(WorkRefused::NotThatWay);
        }
        let puzzle = self.puzzle.as_mut().ok_or(WorkRefused::NotThatWay)?;
        let flip = puzzle.flip(index).ok_or(WorkRefused::NoSuchPart)?;
        self.safe = if flip.solved { Safe::Held } else { Safe::Armed };
        Ok(flip)
    }

    /// How many parts its puzzle has (0 without one).
    pub fn part_count(&self) -> usize {
        self.puzzle.as_ref().map_or(0, |puzzle| puzzle.parts.len())
    }
}
