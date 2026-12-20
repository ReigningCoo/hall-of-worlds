//! Sites made from Saved Areas (`shared::saved_area`): levels as stored,
//! never generated or furnished.

use std::sync::Arc;

use super::site::Plan;
use super::{Generator, Site, SiteLevel};
use crate::poi::PoiKind;
use crate::relief::Relief;
use crate::rng::Seed;
use crate::saved_area::{AreaError, SavedArea};

impl Site {
    /// The site a Saved Area stands for, its levels exactly as stored, drawn
    /// and treated as its `kind`. Refused with every fault `check` finds.
    pub fn from_saved(area: Arc<SavedArea>) -> Result<Self, Vec<AreaError>> {
        let faults = area.check();
        if !faults.is_empty() {
            return Err(faults);
        }
        Ok(Self::of_plan(
            area.kind,
            Seed::new(area.seed),
            area.ruin,
            Plan::Saved(area),
        ))
    }

    /// Whether it was made from a Saved Area.
    pub fn is_saved(&self) -> bool {
        matches!(self.plan, Plan::Saved(_))
    }

    /// Level `index`'s stored heights, when it is a Saved Area's level and
    /// they were written (`relief::LevelGround::Saved`).
    pub fn saved_relief(&self, index: u32) -> Option<Relief> {
        match &self.plan {
            Plan::Saved(area) => {
                let level = area.levels.get(index as usize)?;
                level.relief(index as usize).ok().flatten()
            }
            _ => None,
        }
    }
}

/// Level `index` of a checked area.
pub(super) fn level(area: &SavedArea, index: u32) -> SiteLevel {
    let index = index as usize;
    area.levels[index]
        .site_level(index)
        .expect("checked in Site::from_saved")
}

/// Whether a saved area of `kind` goes up from level 0, as a building's
/// floors do.
pub(super) fn goes_up(kind: PoiKind) -> bool {
    matches!(
        Generator::for_poi(kind),
        Generator::Building(_) | Generator::Farm(_) | Generator::Herbalist(_)
    )
}

/// Whether a saved area of `kind` is a cave's.
pub(super) fn is_cave(kind: PoiKind) -> bool {
    matches!(Generator::for_poi(kind), Generator::Cave(_))
}
