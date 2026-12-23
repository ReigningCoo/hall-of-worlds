//! How hurt someone is as they come into sight (`EntityLook::health`), so
//! health bars are true from the first (shadows plan PR 5). From then on what
//! harms or heals them is told as it happens, and the client refills them.

use serde::{Deserialize, Serialize};

use crate::vitals::{Limits, PER_POINT, Vital, VitalNow, Vitals};

/// Someone's Health at a moment, for anyone who sees them: a share, never how
/// many points.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct HealthSeen {
    /// How much is left, per mille of the most.
    pub left: u16,
    /// Action ticks until it starts refilling: they were hurt or fighting a
    /// moment ago. 0 when it is refilling already, or full.
    pub calm_in: u16,
}

impl HealthSeen {
    /// Unhurt.
    pub const FULL: Self = Self {
        left: 1000,
        calm_in: 0,
    };

    /// Someone's Health at action tick `now`.
    pub fn of(vitals: &Vitals, limits: Limits, now: u64) -> Self {
        Self::told(vitals.told(Vital::Health, limits, now))
    }

    /// Someone's Health as its own player is told it.
    pub fn told(told: VitalNow) -> Self {
        let most = u64::from(told.most.max(1)) * u64::from(PER_POINT);
        let left = u64::from(told.value.milli()) * 1000 / most;
        Self {
            left: left.min(1000) as u16,
            calm_in: told.refills_in.min(u16::MAX.into()) as u16,
        }
    }
}

#[cfg(test)]
mod tests;
