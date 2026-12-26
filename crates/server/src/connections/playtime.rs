//! How long a character has been played, and how long since its player last did
//! anything: playtime only counts while they are about, and the idle are sent away.

use shared::energy::ACTION_TICKS_PER_SECOND;
use shared::protocol::{ButcherAsk, ClientMessage, ServerMessage};
use shared::role::Permission;

use super::Client;
use crate::ServerWorld;

// Footwear wearing as its wearer walks (durability plan PR 4).
mod walk_wear;

/// Action ticks in a minute.
const TICKS_PER_MINUTE: u64 = 60 * ACTION_TICKS_PER_SECOND as u64;

/// Playtime stops counting this long after the player last did anything:
/// 5 minutes of action ticks (owner, 2026-11-06).
pub(crate) const ACTIVE_FOR: u64 = 5 * TICKS_PER_MINUTE;

/// How long a player may do nothing before being disconnected, unless the
/// server says otherwise (`ServerOptions::idle_minutes`, `HOW_IDLE_MINUTES`).
/// Longer than refilling Health and Mana takes, as resting isn't idling.
pub const IDLE_MINUTES: u16 = 15;

/// Playtime and the last thing done, in action ticks: these stop with the
/// clock when paused.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Activity {
    /// All the character's playtime, saved with them (`CharacterSave::playtime`).
    pub(crate) played: u64,
    /// When the player last did something.
    last_done: u64,
    /// The tick playtime has been counted to.
    counted_to: u64,
    /// Wear owed by footwear walked in, clothes and bags worn or carried and
    /// what strikes in a fight,
    /// until a whole hundredth (`shared::durability::WearOwed`).
    pub(crate) wear_owed: shared::durability::WearOwed,
}

impl Activity {
    /// A character joining at `now`, played this long before.
    pub(crate) fn joined(played: u64, now: u64) -> Self {
        Self {
            played,
            last_done: now,
            counted_to: now,
            wear_owed: Default::default(),
        }
    }

    /// The player did something.
    pub(crate) fn did_something(&mut self, now: u64) {
        self.last_done = self.last_done.max(now);
    }

    /// Counts playtime up to `now`, as far as `ACTIVE_FOR` after the player
    /// last did something. Whether it grew.
    pub(crate) fn count(&mut self, now: u64) -> bool {
        let until = now.min(self.last_done + ACTIVE_FOR);
        let grew = until.saturating_sub(self.counted_to);
        self.played += grew;
        self.counted_to = self.counted_to.max(now);
        grew > 0
    }

    /// How long since the player last did anything.
    pub(crate) fn idle_for(&self, now: u64) -> u64 {
        now.saturating_sub(self.last_done)
    }
}

/// Whether this message is the player doing something. Pings, looking items
/// up, an open Butcher panel asking what is left and the like happen by
/// themselves; so do logging in, the host's own settings and the player's
/// difficulty.
pub(super) fn shows_activity(message: &ClientMessage) -> bool {
    !matches!(
        message,
        ClientMessage::Hello { .. }
            | ClientMessage::Login(_)
            | ClientMessage::ChooseCharacter { .. }
            | ClientMessage::CreateCharacter { .. }
            | ClientMessage::Ping { .. }
            | ClientMessage::LookUpItems(_)
            | ClientMessage::Butcher(ButcherAsk::Look { .. })
            | ClientMessage::SetOnline(_)
            | ClientMessage::SetLockdown(_)
            | ClientMessage::SetPaused(_)
            | ClientMessage::SetDifficulty(_)
            | ClientMessage::SetDifficulties(_)
    )
}

impl Client {
    /// Carried yeast and casks let the whole seconds of playtime from
    /// `before` to `played` pass; the player is told of casks soon to be
    /// vinegar; what rots off a stack with no room beside it is dropped at
    /// their feet. `false` if the client is to be disconnected.
    fn age_yeast(&mut self, world: &mut ServerWorld, before: u64, played: u64) -> bool {
        let second = TICKS_PER_MINUTE / 60;
        let secs = (played / second - before / second) as u32;
        let now = crate::quests::unix_now().max(0) as u64;
        if secs == 0 {
            return true;
        }
        let yeast = self.inventory.age_yeast(secs, now).seen();
        // Intermediates rest too (`shared::food`), at a body's warmth.
        let yeast = self.inventory.rest_food(secs, now).seen() || yeast;
        // Everything that decays does (`shared::durability`), spoiling at 0%.
        let decayed = self.inventory.decay(secs, now);
        let yeast = decayed.seen() || yeast;
        for item in decayed.rotted_items() {
            crate::ground::put_down(self, world, item);
            self.ground_told.again = true;
        }
        // Lanterns held or tied burn their oil (`lantern.rs`).
        let yeast = self.burn_lanterns(secs) || yeast;
        // Clothes worn and bags worn or carried wear slowly (`durability`).
        let worn = (self.inventory).wear_with_time(&mut self.activity.wear_owed, secs);
        self.activity.wear_owed.keep_carried(&self.inventory);
        // Their bonuses fade with them, Speed too.
        if worn.seen {
            self.update_speed(world.action_clock.ticks());
        }
        let yeast = worn.seen || yeast;
        let casks = self.inventory.age_casks(secs, now);
        for name in casks.warned {
            if !self.link.send(&ServerMessage::VinegarSoon(name)) {
                return false;
            }
        }
        !(yeast || casks.seen) || self.send_inventory()
    }

    /// Counts its playtime to `now`, rusting skills set aside, and sends it
    /// away if it has done nothing
    /// for `idle_minutes` (0: never). The host, whose server it is, is never
    /// sent away. `false` if the client is to be disconnected.
    pub(super) fn keep_time(&mut self, world: &mut ServerWorld, idle_minutes: u16) -> bool {
        let now = world.action_clock.ticks();
        let before = self.activity.played;
        if self.activity.count(now) {
            self.unsaved = true;
            // Carried yeast and casks go by playtime (`shared::yeast`,
            // `shared::ferment`): their player hears of them each hour.
            let played = self.activity.played;
            if !self.age_yeast(world, before, played) {
                return false;
            }
            // Their companions' things by the same clocks, once a minute.
            let minutes = played / TICKS_PER_MINUTE - before / TICKS_PER_MINUTE;
            if minutes > 0 {
                let now = crate::quests::unix_now().max(0) as u64;
                crate::companions::age_gear(self, world, minutes as u32 * 60, now);
            }
            // Skills rust from disuse, looked at once a minute of playtime.
            if played / TICKS_PER_MINUTE != before / TICKS_PER_MINUTE
                && self.sheet.skills.rust(played)
                && !self.send_sheet(now)
            {
                return false;
            }
        }
        let limit = u64::from(idle_minutes) * TICKS_PER_MINUTE;
        if self.may(Permission::NeverIdle) || limit == 0 || self.activity.idle_for(now) < limit {
            return true;
        }
        bevy::log::info!(
            "{:?} was idle for {idle_minutes} minutes",
            self.character_id
        );
        self.link.send(&ServerMessage::Refused(format!(
            "you were idle for {idle_minutes} minutes"
        )));
        false
    }
}

#[cfg(test)]
mod tests;
