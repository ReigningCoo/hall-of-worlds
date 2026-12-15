//! A known safety or puzzle part in the menu of choices: Work (pulling a
//! lever, turning a key, pushing something held into a hole, flipping a
//! puzzle's part), greyed with the reason for one that isn't worked by hand;
//! out of reach unless within a cell. Picked, it is clicked
//! (`SafetyClicked`, `safety.rs`), walking beside it first.

use bevy::prelude::*;

use super::super::asks::SafetyClicked;
use super::super::disarm::in_reach;
use super::super::known::KnownTraps;
use super::super::safety::by_hand;
use crate::common::{
    FabCategory, FabChosen, FabIcon, FabItem, FabMenu, FabState, MapPosition, fab_slot,
};
use crate::player::Player;

const WORK: &str = "trap.work";

/// Whether the safety at `(x, y)` is a puzzle's part, or a trap's own
/// safety, if either is known there.
fn safety_here(known: &KnownTraps, (x, y): (i64, i64)) -> Option<Result<bool, &'static str>> {
    if known.part_at(x, y).is_some() {
        return Some(Ok(true));
    }
    let (_, safety) = known.safety_at(x, y)?;
    Some(by_hand(safety.kind).map(|_| false))
}

/// Offers Work on a known safety or puzzle part.
pub(in crate::traps) fn offer_safety(
    mut menu: ResMut<FabMenu>,
    known: Res<KnownTraps>,
    player: Single<&MapPosition, With<Player>>,
) {
    let Some(target) = menu.target().filter(|t| t.has(FabCategory::Safety)) else {
        return;
    };
    let Some(cell) = target.cell else {
        return;
    };
    let Some(here) = safety_here(&known, cell) else {
        return;
    };
    let state = match here {
        Err(words) => FabState::Unable(words.to_owned()),
        Ok(_) if in_reach(cell, (player.x, player.y)) => FabState::Ready,
        Ok(_) => FabState::OutOfReach("Too far".to_owned()),
    };
    let item = FabItem::new(WORK, FabIcon::Icon("lorc/lever"), "Work", fab_slot::WORK);
    menu.offer(item.with_state(state));
}

/// Work picked: the safety clicked.
pub(in crate::traps) fn safety_chosen(
    mut chosen: MessageReader<FabChosen>,
    known: Res<KnownTraps>,
    mut clicked: MessageWriter<SafetyClicked>,
) {
    for chosen in chosen.read().filter(|c| c.key == WORK) {
        let Some((x, y)) = chosen.target.cell else {
            continue;
        };
        if let Some(Ok(part)) = safety_here(&known, (x, y)) {
            clicked.write(SafetyClicked { x, y, part });
        }
    }
}
