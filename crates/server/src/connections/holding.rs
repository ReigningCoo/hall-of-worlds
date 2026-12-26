//! Lasting effects laid on a player, and being held still by one
//! (`bonus::Effect::holds_still`): they owe the time it lasts, so can't act
//! until it is over, whatever else ends meanwhile.

use shared::bonus::{Effect, Source, paralysed_for};
use shared::spell::PARALYSED;

use super::Client;

impl Client {
    /// `effect` lies on them from `tick`, with what it changes: attributes,
    /// speed, and time owed for as much longer as it holds them still. The
    /// caller sends the sheet.
    pub(crate) fn lay_effect(&mut self, effect: Effect, tick: u64) {
        let source = effect.source;
        let before = self.sheet.effects.held_by(source, tick);
        let (sheet, situation) = self.sheet_and_situation();
        sheet.add_effect(effect, situation, tick);
        self.refresh_attributes(tick);
        self.update_speed(tick);
        let longer = (self.sheet.effects.held_by(source, tick)).saturating_sub(before);
        self.owe_hold(source, tick, longer);
        self.unsaved = true;
    }

    /// A spell's paralysis that had `before` ticks to go was dispelled, or cut
    /// short, at `tick`: the time they owe for the rest of it comes back.
    pub(super) fn let_go(&mut self, before: u64, tick: u64) {
        let after = paralysed_for(&self.sheet.effects.0, tick);
        let sooner = before.saturating_sub(after);
        self.energy.let_go(tick, self.speed, (before, sooner));
    }

    /// Held still by `source` for `ticks` from `tick`: they owe the time.
    fn owe_hold(&mut self, source: Source, tick: u64, ticks: u64) {
        match source {
            Source::Spell(PARALYSED) => self.energy.paralyse(tick, self.speed, ticks),
            _ => self.energy.hold(tick, self.speed, ticks),
        }
    }

    /// Joining at `tick`: what still holds them goes on holding them.
    pub(super) fn held_on_joining(&mut self, tick: u64) {
        let effects = self.sheet.effects.0.iter();
        let holds: Vec<_> =
            (effects.map(|effect| (effect.source, effect.held_for(tick)))).collect();
        for (source, ticks) in holds {
            self.owe_hold(source, tick, ticks);
        }
    }
}
