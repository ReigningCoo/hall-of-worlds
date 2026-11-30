//! Ranged Attack on the client (ranged weapons plan PR 6): used by hand with
//! no target, it waits for a spot to be chosen (`common::ShotAim`: the next
//! left click or tap on the map, `dungeon_map`'s, gives `AimedAt`), shown
//! as on (the green edge) with a bar saying so; the spot is kept on
//! `Manual::aimed` and Ranged Attack queued, turning to it as it is asked
//! for (`manual.rs`). Esc, moving or using it again stops choosing
//! (`cancel.rs`, `use_slots.rs`). Automatic, it waits for an enemy targeted
//! in range with no wall between (`in_range`, for `use_ability.rs`).

use bevy::prelude::*;
use shared::ability::Ability;
use shared::combat::Body;
use shared::dungeon::Level;
use shared::item::Inventory;
use shared::ranged::{clear_shot, shot_range};

use super::manual::Manual;
use crate::common::{AimedAt, OpenPanels, ProgressAsk, ProgressFill, ShotAim};

/// The aiming bar's key.
const AIM_KEY: &str = "shot-aim";

/// A spot chosen: Ranged Attack queued at it (never taken out of the queue
/// by it, as pressing again would).
pub(super) fn take_aimed(mut aimed: MessageReader<AimedAt>, mut manual: ResMut<Manual>) {
    for AimedAt(spot) in aimed.read() {
        manual.aimed = Some(*spot);
        let thing = Ability::RangedAttack.into();
        if !manual.queued.contains(&thing) {
            manual.queued.push_back(thing);
        }
    }
}

/// While choosing where to shoot: Ranged Attack shown as on, and a bar
/// saying what to do.
pub(super) fn show_aiming(
    aim: Res<ShotAim>,
    mut panels: ResMut<OpenPanels>,
    mut asks: MessageWriter<ProgressAsk>,
) {
    if !aim.is_changed() {
        return;
    }
    OpenPanels::tell(&mut panels, Ability::RangedAttack, aim.0);
    asks.write(match aim.0 {
        true => ProgressAsk::open(
            AIM_KEY,
            "Click or tap where to shoot",
            ProgressFill::Share(0.0),
        ),
        false => ProgressAsk::Cancel(AIM_KEY.to_owned()),
    });
}

/// Whether a shot with what `carried` holds would reach `them` from `me`
/// now: in its range, with no wall between.
pub(super) fn in_range(
    level: &Level,
    (carried, strength): (&Inventory, u16),
    me: &Body,
    them: &Body,
) -> bool {
    shot_range(carried, strength)
        .is_some_and(|range| me.at.distance(them.at) <= range && clear_shot(level, me.at, them.at))
}
