//! Each tier's bedroom layout, seen from the door: cells `(across, deep)`,
//! `across` along the door's wall from its north or west end, `deep` in from
//! it, the door before `(across of the door, 0)`. Beds first.
//!
//! ```text
//! Simple Room 3 × 3    Comfortable 4 × 4   Fine Room 5 × 7     Luxury Suite 9 × 7
//!  door above .         door above .        door above .        door above .
//!  . . .                C . . W             . . . . .           . . . . . . . . .
//!  S . S                C . . .             . . . . c           . . . . . . . . .
//!  S c S                S . S S             W . . . C           C . . . . . . . C
//!                       S . S S             W . . . C           C . . . . . . . C
//!                                           . . . . .           . . . . . . . . .
//!                                           S S D D S           S S D D . . . S S
//!                                           S S D D S           S S D D W W . S S
//! ```
//!
//! `S` a single bed, `D` the double, `C` a large chest, `c` a small one,
//! `W` / `w` a wide / narrow wardrobe; chests and wardrobes with their backs
//! to the nearest wall, open floor before them. In the Simple Room (owner,
//! 2026-12-18) no wardrobe and one chest between the beds' heads; its
//! hirelings stand by the door (`KeptSpots` takes a cell by the door first),
//! leaving the cell before the chest to wait on. Elsewhere every bed's head
//! is to the far wall, a free cell before its foot for its hireling.

use crate::chest::{Chest, Wardrobe};
use crate::furniture::{Bed, Furniture};

/// One of a room's walls, seen from its door.
#[derive(Clone, Copy, Debug)]
pub(in crate::inn::furnish) enum Wall {
    /// Across from the door.
    Far,
    /// At the start of `across` (the north or west end of the door's wall).
    Start,
    /// At its end.
    End,
}

/// One piece of a layout: what it is, its first and last cells, and the
/// wall its back is to.
pub(in crate::inn::furnish) struct Placed {
    pub(in crate::inn::furnish) furniture: Furniture,
    pub(in crate::inn::furnish) from: (i64, i64),
    pub(in crate::inn::furnish) to: (i64, i64),
    pub(in crate::inn::furnish) wall: Wall,
}

impl Placed {
    /// Its `(long, short)` for `against_wall`.
    pub(super) fn size(&self) -> (u8, u8) {
        match self.furniture {
            Furniture::Bed { bed } => (bed.length(), bed.width()),
            Furniture::Chest { chest } => (chest.length(), 1),
            Furniture::Wardrobe { wardrobe } => (wardrobe.length(), 1),
            _ => (1, 1),
        }
    }
}

pub(in crate::inn::furnish) const fn bed(
    bed: Bed,
    from: (i64, i64),
    to: (i64, i64),
    wall: Wall,
) -> Placed {
    Placed {
        furniture: Furniture::Bed { bed },
        from,
        to,
        wall,
    }
}

pub(in crate::inn::furnish) const fn chest(
    chest: Chest,
    from: (i64, i64),
    to: (i64, i64),
    wall: Wall,
) -> Placed {
    Placed {
        furniture: Furniture::Chest { chest },
        from,
        to,
        wall,
    }
}

pub(in crate::inn::furnish) const fn wardrobe(
    wardrobe: Wardrobe,
    from: (i64, i64),
    to: (i64, i64),
    wall: Wall,
) -> Placed {
    Placed {
        furniture: Furniture::Wardrobe { wardrobe },
        from,
        to,
        wall,
    }
}

use Bed::{Double, Single};
use Chest::{Large, Small};
use Wall::{End, Far, Start};
use Wardrobe::{Narrow, Wide};

/// No wardrobe, one chest between the beds' heads (owner, 2026-12-18).
const SIMPLE: [Placed; 3] = [
    bed(Single, (0, 1), (0, 2), Far),
    bed(Single, (2, 1), (2, 2), Far),
    chest(Small, (1, 2), (1, 2), Far),
];

const COMFORTABLE: [Placed; 5] = [
    bed(Single, (0, 2), (0, 3), Far),
    bed(Single, (2, 2), (2, 3), Far),
    bed(Single, (3, 2), (3, 3), Far),
    chest(Large, (0, 0), (0, 1), Start),
    wardrobe(Narrow, (3, 0), (3, 0), End),
];

const FINE: [Placed; 7] = [
    bed(Single, (0, 5), (0, 6), Far),
    bed(Single, (1, 5), (1, 6), Far),
    bed(Double, (2, 5), (3, 6), Far),
    bed(Single, (4, 5), (4, 6), Far),
    chest(Small, (4, 1), (4, 1), End),
    chest(Large, (4, 2), (4, 3), End),
    wardrobe(Wide, (0, 2), (0, 3), Start),
];

const LUXURY: [Placed; 8] = [
    bed(Single, (0, 5), (0, 6), Far),
    bed(Single, (1, 5), (1, 6), Far),
    bed(Double, (2, 5), (3, 6), Far),
    bed(Single, (7, 5), (7, 6), Far),
    bed(Single, (8, 5), (8, 6), Far),
    chest(Large, (0, 2), (0, 3), Start),
    chest(Large, (8, 2), (8, 3), End),
    wardrobe(Wide, (4, 6), (5, 6), Far),
];

/// Tier `tier`'s layout (a tier past the largest has the largest's).
pub(super) fn layout(tier: u8) -> &'static [Placed] {
    match tier {
        1 => &SIMPLE,
        2 => &COMFORTABLE,
        3 => &FINE,
        _ => &LUXURY,
    }
}
