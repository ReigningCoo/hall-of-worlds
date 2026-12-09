//! The kinds of road, from the smallest to the largest.

use serde::{Deserialize, Serialize};

use crate::poi::PoiKind;

/// The fastest any road is, in percent of open land (`speed_percent`), which
/// route searches must allow for.
pub const FASTEST_PERCENT: u32 = 200;

/// What a road is like. Ordered smallest first, so the larger of two is `max`:
/// where roads overlap, the larger is drawn on top (owner's rule).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum RoadKind {
    /// A footpath, between hamlets: the colour of the land it crosses.
    Path,
    /// A dirt track, between villages.
    Track,
    /// A stone roadway, between towns.
    Road,
    /// A paved highway, between cities. Rare, as cities are.
    Highway,
}

impl RoadKind {
    /// Every kind, smallest first.
    pub const ALL: [RoadKind; 4] = [Self::Path, Self::Track, Self::Road, Self::Highway];

    /// The road a town of this kind builds, or `None` if it isn't a town.
    pub fn of_town(kind: PoiKind) -> Option<Self> {
        match kind {
            PoiKind::Hamlet => Some(Self::Path),
            PoiKind::Village => Some(Self::Track),
            PoiKind::Town => Some(Self::Road),
            PoiKind::City => Some(Self::Highway),
            _ => None,
        }
    }

    /// The road between two towns: the one the smaller of them builds (owner's
    /// choice), so a highway only joins two cities.
    pub fn between(a: PoiKind, b: PoiKind) -> Option<Self> {
        Some(Self::of_town(a)?.min(Self::of_town(b)?))
    }

    /// The road a clue poi (one of the largest, left hidden) would build, as if
    /// it were a town, or `None` if it isn't one: pyramids a path (as a
    /// hamlet), towers a track (as a village), castles and forts a road (as a
    /// town; owner's choice for forts).
    pub fn of_clue(kind: PoiKind) -> Option<Self> {
        match kind {
            PoiKind::StonePyramid | PoiKind::SandPyramid => Some(Self::Path),
            PoiKind::StoneTower | PoiKind::WoodenTower => Some(Self::Track),
            PoiKind::Castle | PoiKind::Fort => Some(Self::Road),
            _ => None,
        }
    }

    /// The spur between a clue poi and a town, either way round: the smaller
    /// of the two roads they build, as `between`. `None` unless one is a
    /// clue poi and the other a town.
    pub fn spur(a: PoiKind, b: PoiKind) -> Option<Self> {
        let pair = |clue, town| Some(Self::of_clue(clue)?.min(Self::of_town(town)?));
        pair(a, b).or_else(|| pair(b, a))
    }

    /// How fast walking along a road of this kind is, in percent of walking
    /// over open land: 1.25 times for a path up to twice for a highway
    /// (owner's figures).
    pub fn speed_percent(self) -> u32 {
        match self {
            Self::Path => 125,
            Self::Track => 150,
            Self::Road => 175,
            Self::Highway => FASTEST_PERCENT,
        }
    }

    /// How much climbing counts when a road of this kind is laid, in percent of
    /// what it costs walkers. Paths follow exactly the walkers' rules; larger
    /// roads mind slopes less, so they run straighter (owner: highways are 15%
    /// more likely to change elevation; 20% made them too straight).
    pub fn slope_percent(self) -> u32 {
        match self {
            Self::Path => 100,
            Self::Track => 93,
            Self::Road => 87,
            Self::Highway => 85,
        }
    }
}
