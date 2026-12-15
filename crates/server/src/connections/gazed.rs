//! A floating eye's gaze on a player (Bestiary plan PR 16): the eye's Mind row
//! against theirs and their Warding (`spell::gaze_holds`), and if it holds
//! they stand still for a few seconds (`spell::gazed`), the energy it lasts
//! spent at once as Earth's paralysis does. Not again while still held.

use shared::bonus::Source;
use shared::id::Id;
use shared::spell::{gaze_holds, gaze_resistance, gazed};

use super::Client;
use crate::combat::luck;

/// The eye `eye`'s gaze of `power` falls on `client` at `tick`: whether it
/// held them.
pub(crate) fn gaze_on_player(client: &mut Client, (eye, power): (Id, u64), tick: u64) -> bool {
    let effects = &client.sheet.effects.0;
    if effects
        .iter()
        .any(|e| e.source == Source::Gazed && e.lasts(tick))
    {
        return false;
    }
    let mind = gaze_resistance(&client.bonused.attributes, Some(&client.sheet.skills));
    let resistance = mind * client.bonused.resisting / 1000;
    let mut rng = luck(tick, eye, client.entity_id());
    if !gaze_holds(power, resistance, &mut rng) {
        return false;
    }
    let effect = gazed(tick);
    let ticks = effect.end.unwrap_or(tick).saturating_sub(tick);
    let (sheet, situation) = client.sheet_and_situation();
    sheet.add_effect(effect, situation, tick);
    client.refresh_attributes(tick);
    client.update_speed(tick);
    let cost = u32::try_from(u64::from(client.speed) * ticks).unwrap_or(u32::MAX);
    client.energy.spend(tick, client.speed, cost);
    client.unsaved = true;
    client.send_sheet(tick);
    true
}

#[cfg(test)]
impl Client {
    /// Whether the player has the energy to act at `tick`, for tests.
    pub(crate) fn ready_for_test(&self, tick: u64) -> bool {
        self.energy.ready(tick, self.speed)
    }
}
