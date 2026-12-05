//! Moving things in and out of bags shown (durability plan PR 4): the time
//! it keeps the player waiting, longer as worn bags wear, as a "Rummaging in
//! a bag" progress bar (`progress`) while it is a second or more, the same
//! as changing clothes' (`dressing_bar`).

use bevy::prelude::*;
use shared::energy::ACTION_TICKS_PER_SECOND;

use super::dressing_bar::DressingWait;
use crate::common::{PlayerSpeed, ProgressAsk, Rummaging};

/// The bar's key and words.
const KEY: &str = "rummaging";
const TEXT: &str = "Rummaging in a bag";

/// When the wait for moving things in and out of bags began and ends.
#[derive(Resource, Default)]
pub(super) struct RummageWait(DressingWait);

pub(super) fn take_rummaging(
    mut rummaging: MessageReader<Rummaging>,
    speed: Option<Res<PlayerSpeed>>,
    time: Res<Time>,
    mut wait: ResMut<RummageWait>,
    mut progress: MessageWriter<ProgressAsk>,
) {
    let per_second = speed.map_or(1, |speed| speed.0.max(1)) as f64 * ACTION_TICKS_PER_SECOND;
    let now = time.elapsed_secs_f64();
    let mut changed = false;
    for &Rummaging(cost) in rummaging.read() {
        if cost > 0 {
            wait.0.add(cost as f64 / per_second, now);
            changed = true;
        }
    }
    // The bar finishes by itself once full.
    if let Some(fill) = wait.0.bar().filter(|_| changed) {
        progress.write(ProgressAsk::open(KEY, TEXT, fill));
    }
}
