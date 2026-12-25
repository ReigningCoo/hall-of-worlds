//! How a relit gate comes back: quickly at first and ever more slowly, on a
//! logarithmic curve, in whole numbers.

use super::RECOVERY_TICKS;

/// A gate fully back, in the thousandths `share` counts.
pub const FULL_RECOVERY: u32 = 1000;
/// As far as the curve goes. The last tenth comes back all at once when the
/// hour is up, so that being restored is a moment to see and not the end of a
/// slope too gentle to notice.
pub const LAST_RECOVERY: u32 = 900;

/// The curve is how often a number has doubled as it grows steadily from 1 to
/// 2^`DOUBLINGS` over the hour: half way there after about 7 minutes.
const DOUBLINGS: u32 = 6;
/// Binary places the sums below keep.
const PLACES: u32 = 16;
const ONE: u64 = 1 << PLACES;

/// How much is back this many ticks after relighting.
pub(super) fn recovery(elapsed: u64) -> u32 {
    let elapsed = elapsed.min(RECOVERY_TICKS);
    let grown = ONE + ((ONE << DOUBLINGS) - ONE) * elapsed / RECOVERY_TICKS;
    // Its logarithm: whole doublings, then how far it is to the next in a
    // straight line, which never falls back.
    let whole = grown.ilog2() - PLACES;
    let part = (grown >> whole) - ONE;
    let doubled = (u64::from(whole) << PLACES) + part;
    (u64::from(LAST_RECOVERY) * doubled / (u64::from(DOUBLINGS) << PLACES)) as u32
}
