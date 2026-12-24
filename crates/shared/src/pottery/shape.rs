//! What Greenware was thrown as: the vessel and the size the wheel gave it,
//! kept until it is fired.

use serde::{Deserialize, Serialize};

use crate::craft::Draft;
use crate::creature::Size;
use crate::vessel::VesselKind;

/// The vessel (for a vessel) and size a pot was thrown to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct PotShape {
    pub vessel: Option<VesselKind>,
    pub size: Option<Size>,
}

impl PotShape {
    /// The shape `draft` is thrown to.
    pub fn of(draft: &Draft) -> Self {
        Self {
            vessel: draft.request.vessel,
            size: draft.size,
        }
    }

    /// `draft` as this pot fires: of its vessel and size. `None` when the
    /// draft asks for another of either.
    pub fn fired_as(self, draft: &Draft) -> Option<Draft> {
        let mut fired = *draft;
        let other = |asked: bool, same: bool| asked && !same;
        if other(
            draft.request.vessel.is_some(),
            draft.request.vessel == self.vessel,
        ) || other(draft.size.is_some(), draft.size == self.size)
        {
            return None;
        }
        fired.request.vessel = self.vessel;
        fired.size = self.size;
        Some(fired)
    }
}
