//! Sky safeties at work (traps plan PR 2): a trap kept safe by the time of
//! day, a sun or a moon, worked out from `shared::celestial` whenever asked,
//! never kept as `Safe`. Both sides can tell, as they share the sky.

use super::{SafetyKind, SetTrap, Sky};
use crate::celestial::Celestial;

impl Sky {
    /// Whether it keeps its trap safe at `hours` of world time on a world
    /// with this sky. A sun or moon the world hasn't got never does.
    pub fn holds(self, sky: &Celestial, hours: f64) -> bool {
        match self {
            Self::Hours { from, to } => {
                let hour = hours.rem_euclid(24.0) as u8;
                match from <= to {
                    true => from <= hour && hour < to,
                    false => hour >= from || hour < to,
                }
            }
            Self::SunUp(n) => body_up(sky, hours, sun(sky, n)) == Some(true),
            Self::SunDown(n) => body_up(sky, hours, sun(sky, n)) == Some(false),
            Self::MoonUp(n) => body_up(sky, hours, moon(sky, n)) == Some(true),
            Self::MoonDown(n) => body_up(sky, hours, moon(sky, n)) == Some(false),
        }
    }
}

impl SetTrap {
    /// Whether it is safe at `now_ms` on the server's clock and `hours` of
    /// world time: its safety worked (`safe`), or its sky's time.
    pub fn is_safe_now(&self, now_ms: u64, sky: &Celestial, hours: f64) -> bool {
        self.safe.is_safe(now_ms)
            || matches!(
                self.safety.map(|safety| safety.kind),
                Some(SafetyKind::Sky(time)) if time.holds(sky, hours)
            )
    }

    /// Whether it can go off now: not spent, not safe.
    pub fn is_ready_now(&self, now_ms: u64, sky: &Celestial, hours: f64) -> bool {
        !self.spent && !self.is_safe_now(now_ms, sky, hours)
    }
}

fn sun(sky: &Celestial, n: u8) -> Option<usize> {
    (usize::from(n) < sky.sun_count()).then_some(usize::from(n))
}

fn moon(sky: &Celestial, n: u8) -> Option<usize> {
    (usize::from(n) < sky.moon_count()).then_some(sky.sun_count() + usize::from(n))
}

fn body_up(sky: &Celestial, hours: f64, index: Option<usize>) -> Option<bool> {
    Some(sky.at(hours).get(index?)?.is_up())
}
