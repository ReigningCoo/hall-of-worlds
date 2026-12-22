//! Where on a beast's back a load goes: between two humps, round one, behind high
//! shoulders, else the middle of the back.

use shared::body::{Layout, RINGS};

use super::super::skin::{ONE_HUMP, TWO_HUMPS};

/// A stretch of the back, in shares of the trunk from the rump to the neck.
#[derive(Clone, Copy, Debug)]
pub(super) struct Place {
    pub(super) from: f32,
    pub(super) to: f32,
    /// Where the hump that stands up through it does.
    pub(super) hump: Option<[f32; 2]>,
}

impl Place {
    pub(super) fn middle(&self) -> f32 {
        (self.from + self.to) / 2.0
    }
}

/// Where a load goes on this back; `usual` where nothing on it is in the way.
pub(super) fn on_back(layout: &Layout, [from, to]: [f32; 2]) -> Place {
    let rings = &layout.spine.rings;
    let (first, last) = (rings[0].along as f32, rings[RINGS - 1].along as f32);
    let share = |back: f32| (back * layout.spine.shoulders as f32 - first) / (last - first);
    match (layout.parts.humps, layout.parts.hump_along) {
        (2.., _) => {
            let ([behind, before], long) = TWO_HUMPS;
            Place {
                from: share(behind + long * 0.8),
                to: share(before - long * 0.8),
                hump: None,
            }
        }
        (1, 0) => {
            let ([middle], long) = ONE_HUMP;
            let around = |out: f32| [share(middle - long * out), share(middle + long * out)];
            let [from, to] = around(0.95);
            Place {
                from,
                to,
                hump: Some(around(0.6)),
            }
        }
        // High shoulders.
        (1, _) => Place {
            from: 0.36,
            to: 0.64,
            hump: None,
        },
        _ => Place {
            from,
            to,
            hump: None,
        },
    }
}
