//! A player's Health and Mana (`shared::vitals`): telling the client when they
//! change, and the dev tools that change them.

use shared::bonus::{Cancel, Effect};
use shared::protocol::{DEV_BONUS, DEV_BONUS_TICKS, DevVitals, ServerMessage};
use shared::sheet::Situation;
use shared::vitals::{Limits, Points, Vital, VitalNow};

use super::Client;

impl Client {
    /// The most Health and Mana its character can have at this tick, and how
    /// fast they refill on its difficulty.
    pub(crate) fn limits(&self, now: u64) -> Limits {
        self.sheet.limits(self.situation(), now)
    }

    /// What its sheet's limits go by besides the sheet: what it wears as last
    /// taken in (`bonuses.rs`), its playtime and difficulty.
    pub(super) fn situation(&self) -> Situation<'_> {
        Situation {
            worn: &self.bonused.wearing,
            playtime: self.activity.played,
            refill: self.playing_on().refill_ticks(),
        }
    }

    /// Tells the client its Health and Mana as they are now, never when a
    /// poison it hasn't recognised starts. `false` if it has gone.
    /// Its group is told them too (`group.rs`).
    pub(super) fn send_vitals(&mut self, now: u64) -> bool {
        self.vitals_told = Some(self.limits(now));
        self.vitals_changed();
        let (health, mana) = self.told_vitals(now);
        self.link.send(&ServerMessage::Vitals {
            who: None,
            health,
            mana,
        })
    }

    /// Its Health and Mana as told, to its player or its group: hidden
    /// poisons' starts left out (`Sheet::told_limits`).
    pub(super) fn told_vitals(&self, now: u64) -> (VitalNow, VitalNow) {
        let limits = self.sheet.told_limits(self.situation(), now);
        let vitals = &self.sheet.vitals;
        let told = |vital| vitals.told(vital, limits, now);
        (told(Vital::Health), told(Vital::Mana))
    }

    /// Every tick: takes in a change to what it wears, forgets effects that
    /// have ended (sending the sheet again), and tells the client if its
    /// attributes or how much there can be have changed (refilling it works
    /// out itself). `false` if it has gone.
    pub(super) fn keep_vitals(&mut self, now: u64) -> bool {
        self.keep_worn(now);
        let (sheet, situation) = self.sheet_and_situation();
        if sheet.forget_ended(situation, now) {
            self.unsaved = true;
            // A spell's chill may have ended (`spell::CHILLED`).
            self.update_speed(now);
            // Its Character panel shows the changes.
            if !self.send_sheet(now) {
                return false;
            }
        }
        self.refresh_attributes(now);
        if !self.tell_attributes() {
            return false;
        }
        if self.vitals_told == Some(self.limits(now)) {
            return true;
        }
        self.send_vitals(now)
    }

    /// Dev tools: harms, spends, fills or raises them as asked, and says so.
    pub(super) fn dev_vitals(&mut self, what: DevVitals, now: u64) -> bool {
        if let DevVitals::Hurt(_) = what {
            // Being hurt ends what it ends, restoring counted up to the harm.
            self.cancel_effects(Cancel::Hurt, now);
        }
        let limits = self.limits(now);
        let played = self.activity.played;
        let (sheet, situation) = self.sheet_and_situation();
        let vitals = &mut sheet.vitals;
        match what {
            DevVitals::Hurt(amount) => vitals.hurt(Points::whole(amount), limits, now, played),
            DevVitals::SpendMana(amount) => {
                vitals.spend_mana(Points::whole(amount), limits, now, played);
            }
            DevVitals::Fill => vitals.fill(),
            DevVitals::Bonus => {
                let bonus = Effect::dev_bonus(DEV_BONUS, now, now + DEV_BONUS_TICKS);
                sheet.add_effect(bonus, situation, now);
            }
        }
        self.unsaved = true;
        // Practice and effects are on the sheet, for the Character panel.
        self.send_sheet(now) && self.send_vitals(now)
    }
}
