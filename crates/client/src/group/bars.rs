//! Members' bars kept full, refilled locally from what the server last told
//! (`ToldVitals::now`), and a click or tap on an entry targeting its member.

use bevy::prelude::*;

use super::entries::{MemberBar, MemberEntry};
use crate::common::{OwnGroup, Target};
use crate::widgets::{ButtonPressed, Progress};

/// How full a bar is: `value` of `most`, nothing when there is no most.
pub(super) fn share(value: f32, most: u32) -> f32 {
    match most {
        0 => 0.0,
        most => (value / most as f32).clamp(0.0, 1.0),
    }
}

pub(super) fn fill_bars(
    group: Res<OwnGroup>,
    time: Res<Time>,
    mut bars: Query<(&MemberBar, &mut Progress)>,
) {
    let now = time.elapsed_secs_f64();
    for (bar, mut progress) in &mut bars {
        let full = group.vitals.get(&bar.who).map_or(0.0, |told| {
            let (health, mana) = told.now(now);
            match bar.mana {
                true => share(mana, told.mana.most),
                false => share(health, told.health.most),
            }
        });
        if progress.0 != full {
            progress.0 = full;
        }
    }
}

/// A click or tap on an entry targets its member (as a right click on their
/// token would): seen or not, as a target out of sight stays the target.
pub(super) fn target_member(
    mut pressed: MessageReader<ButtonPressed>,
    entries: Query<&MemberEntry>,
    mut target: ResMut<Target>,
) {
    for ButtonPressed(entity) in pressed.read() {
        if let Ok(MemberEntry(who)) = entries.get(*entity) {
            target.0 = Some(*who);
        }
    }
}
