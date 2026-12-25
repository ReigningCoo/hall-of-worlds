//! How often the key beyond the Hall may be tried: a few times together, then
//! once each `TRY_EVERY`. Even someone told which 8 runes it is made of would
//! need months to go through their 40,320 orders (Claude's guess).

use crate::energy::ACTION_TICKS_PER_SECOND;

/// The ticks of action time that give a character another try: 10 minutes.
pub const TRY_EVERY: u64 = 10 * 60 * ACTION_TICKS_PER_SECOND as u64;
/// How many tries they have at most.
pub const TRIES: u64 = 5;

/// A try at tick `now`, by a character who will have all their tries again at
/// tick `whole` (0 at first): when they will after it, or how many ticks they
/// must wait before they may.
pub fn try_key(whole: u64, now: u64) -> Result<u64, u64> {
    let after = whole.max(now) + TRY_EVERY;
    let soonest = after.saturating_sub(TRIES * TRY_EVERY);
    if now >= soonest {
        Ok(after)
    } else {
        Err(soonest - now)
    }
}
