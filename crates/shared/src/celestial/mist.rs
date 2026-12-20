//! When radiation fog forms (fog plan PR 3): late in the night, thickest at
//! the main sun's rising, gone a little after.

use core::f64::consts::{PI, TAU};

use super::{Celestial, DAY_HOURS};

/// The share of the main sun's day before its rising when mist starts
/// gathering, and after it when the mist has burnt off: about 3.6 hours and
/// 1.4 hours of a 24-hour day. First guesses.
const BEFORE_RISING: f64 = 0.15;
const AFTER_RISING: f64 = 0.06;

impl Celestial {
    /// How much this time of day favours radiation fog, `0..=1`: rising from
    /// 0 late in the night to 1 as the main sun rises, back to 0 a little
    /// after. 0 on a world with no suns.
    pub fn misty_hour(&self, hours: f64) -> f64 {
        let Some(sun) = self.suns.first() else {
            return 0.0;
        };
        // Where the sun is in its day, as a share from noon, -0.5..0.5.
        let from_noon = ((TAU * (hours - sun.noon) / sun.period + PI).rem_euclid(TAU) - PI) / TAU;
        let rising = -self.daylight_hours / DAY_HOURS / 2.0;
        let since = from_noon - rising;
        if since < -BEFORE_RISING || since > AFTER_RISING {
            0.0
        } else if since <= 0.0 {
            1.0 + since / BEFORE_RISING
        } else {
            1.0 - since / AFTER_RISING
        }
    }
}
