//! How thick the fog is drawn on each cell over the sight mask's area,
//! eased towards the level's fog as it comes and goes, and the picture the
//! shader reads it from: a texel a cell, red the thickness, green how much
//! is steam, blue how much is a spell's, alpha whether the cell is open (no
//! fog is drawn over walls, which are thin).

use bevy::prelude::*;
use shared::dungeon::Level;
use shared::fog::{FogDensity, STEAM};

use super::super::CELL_SIZE;
use super::spell::SpellFog;
use crate::common::DrawOrigin;

/// How fast fog thickens and clears, in full thickness a second.
const THICKENS: f32 = 1.5;
const CLEARS: f32 = 0.5;
/// How fast its tint follows, in a second.
const TINTS: f32 = 3.0;
/// The most cells the field covers each way.
const MOST_CELLS: i64 = 256;
/// Thinner than this is no fog at all.
const NONE: f32 = 1.0 / 512.0;

/// A rectangle of cells, counted as the level counts them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct CellRect {
    pub(super) x: i64,
    pub(super) y: i64,
    pub(super) width: i64,
    pub(super) height: i64,
}

impl CellRect {
    /// The cells under `min` to `max` (world `x`, `z`), as far as `bounds`
    /// (`Level::bounds`) go.
    pub(super) fn over(
        (min, max): (Vec2, Vec2),
        origin: DrawOrigin,
        bounds: (i64, i64, i64, i64),
    ) -> Option<Self> {
        let (low_x, low_y) = origin.cell_of(min / CELL_SIZE);
        let (high_x, high_y) = origin.cell_of(max / CELL_SIZE);
        let (bx, by, bw, bh) = bounds;
        let x = low_x.max(bx);
        let y = low_y.max(by);
        let width = (high_x.min(bx + bw - 1) - x + 1).min(MOST_CELLS);
        let height = (high_y.min(by + bh - 1) - y + 1).min(MOST_CELLS);
        (width > 0 && height > 0).then_some(Self {
            x,
            y,
            width,
            height,
        })
    }

    /// Where `(x, y)` is in a row-by-row list of the rectangle's cells.
    pub(super) fn index(self, x: i64, y: i64) -> Option<usize> {
        let (dx, dy) = (x - self.x, y - self.y);
        let inside = (0..self.width).contains(&dx) && (0..self.height).contains(&dy);
        inside.then(|| (dy * self.width + dx) as usize)
    }

    pub(super) fn len(self) -> usize {
        (self.width * self.height) as usize
    }

    /// Every cell, row by row.
    pub(super) fn cells(self) -> impl Iterator<Item = (i64, i64)> {
        (self.y..self.y + self.height)
            .flat_map(move |y| (self.x..self.x + self.width).map(move |x| (x, y)))
    }
}

/// The fog drawn on a cell: how thick (0 to 1, 1 as thick as steam), and how
/// much of it is steam and a spell's (0 to 1), for its tint, and whether the
/// cell is open (not a wall).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Mist {
    pub(super) thick: f32,
    pub(super) steam: f32,
    pub(super) spell: f32,
    pub(super) open: bool,
}

impl Mist {
    /// The fog on `(x, y)` now: the level's (the weather's on outside cells)
    /// or the thickest cloud a spell left there, whichever is thicker.
    pub(super) fn of(level: &Level, spell: &SpellFog, (x, y): (i64, i64), now: f64) -> Self {
        if !level.contains(x, y) {
            return Self::default();
        }
        let weather = level.fog_at(x, y);
        let cloud = spell.at((x, y), now);
        let thick = weather.max(cloud);
        let by_spell = cloud > 0 && cloud >= weather;
        Self {
            thick: share(thick),
            steam: if by_spell && cloud == STEAM { 1.0 } else { 0.0 },
            spell: if by_spell { 1.0 } else { 0.0 },
            open: !level.is_wall(x, y),
        }
    }

    /// Eased `seconds` towards `wanted`; the tint only moves where fog is
    /// wanted, so fog clearing keeps its colour.
    pub(super) fn towards(self, wanted: Self, seconds: f32) -> Self {
        let thick = if wanted.thick > self.thick {
            (self.thick + THICKENS * seconds).min(wanted.thick)
        } else {
            (self.thick - CLEARS * seconds).max(wanted.thick)
        };
        let step = TINTS * seconds;
        let tint = |now: f32, to: f32| now + (to - now).clamp(-step, step);
        let thin = self.thick <= NONE;
        let (steam, spell) = if thin {
            (wanted.steam, wanted.spell)
        } else if wanted.thick > NONE {
            (
                tint(self.steam, wanted.steam),
                tint(self.spell, wanted.spell),
            )
        } else {
            (self.steam, self.spell)
        };
        Self {
            thick,
            steam,
            spell,
            open: wanted.open,
        }
    }

    pub(super) fn is_fog(self) -> bool {
        self.thick > NONE
    }

    fn texel(self) -> [u8; 4] {
        let byte = |share: f32| (share.clamp(0.0, 1.0) * 255.0).round() as u8;
        let open = if self.open { 255 } else { 0 };
        [byte(self.thick), byte(self.steam), byte(self.spell), open]
    }
}

fn share(density: FogDensity) -> f32 {
    f32::from(density) / f32::from(STEAM)
}

/// The fog drawn on every cell of `rect`, and its picture.
#[derive(Resource, Default)]
pub(super) struct FogField {
    pub(super) rect: Option<CellRect>,
    pub(super) mists: Vec<Mist>,
    pub(super) image: Option<Handle<Image>>,
    /// Counts each time the picture is made or written again.
    pub(super) written: u32,
}

impl FogField {
    /// Moves onto `rect`, keeping the fog on cells in both.
    pub(super) fn refit(&mut self, rect: Option<CellRect>) {
        if rect == self.rect {
            return;
        }
        let mut mists = vec![Mist::default(); rect.map_or(0, CellRect::len)];
        if let (Some(old), Some(new)) = (self.rect, rect) {
            for (i, cell) in new.cells().enumerate() {
                if let Some(j) = old.index(cell.0, cell.1) {
                    mists[i] = self.mists[j];
                }
            }
        }
        self.rect = rect;
        self.mists = mists;
    }

    /// Forgets all fog (on going to another level).
    pub(super) fn forget(&mut self) {
        self.mists.fill(Mist::default());
    }

    /// Eases every cell `seconds` towards `wanted`; whether any changed.
    pub(super) fn ease(&mut self, wanted: impl Fn((i64, i64)) -> Mist, seconds: f32) -> bool {
        let Some(rect) = self.rect else {
            return false;
        };
        let mut changed = false;
        for (mist, cell) in self.mists.iter_mut().zip(rect.cells()) {
            let next = mist.towards(wanted(cell), seconds);
            changed |= next != *mist;
            *mist = next;
        }
        changed
    }

    /// Whether any cell has fog.
    pub(super) fn any(&self) -> bool {
        self.mists.iter().any(|mist| mist.is_fog())
    }

    /// The picture's bytes, four a cell, row by row.
    pub(super) fn texels(&self) -> Vec<u8> {
        self.mists.iter().flat_map(|mist| mist.texel()).collect()
    }
}
