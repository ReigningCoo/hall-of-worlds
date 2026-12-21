//! Which cells glint, from what the level is: nothing else.

use std::collections::BTreeMap;

use shared::hall::{self, WALKWAY_ROWS};
use shared::inn;
use shared::protocol::{LevelInfo, LevelKind};

/// What glints: the Hall's way in, or the inn's way out (the two floor cells
/// inside its entrance door and the door's own cell, as the Hall's golden
/// tile marks the cell stepped onto to go through; from the usual view it
/// shows as a doorstep below the closed door).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Glint {
    WayIn,
    WayOut,
}

/// The cells that glint on the level shown, by cell as the client counts it.
pub(super) fn glinting(info: Option<&LevelInfo>) -> BTreeMap<(i64, i64), Glint> {
    let Some(info) = info else {
        return BTreeMap::new();
    };
    match info.kind {
        LevelKind::Hall { origin } => {
            let (min_x, _, width, _) = info.bounds;
            (min_x..min_x + width)
                .flat_map(|x| [(x, -1), (x, WALKWAY_ROWS)])
                .filter(|&(x, y)| hall::inn_way(x + origin, y).is_some())
                .map(|cell| (cell, Glint::WayIn))
                .collect()
        }
        LevelKind::Inn if info.index == inn::GROUND => (inn::spots::WAY_OUT.into_iter())
            .chain([inn::spots::ENTRANCE])
            .map(|cell| (cell, Glint::WayOut))
            .collect(),
        _ => BTreeMap::new(),
    }
}
