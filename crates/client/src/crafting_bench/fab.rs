//! Benches, racks and chests in the menu of choices (FAB menu plan PR 3):
//! Use on a bench, rack or counter (`Bench`), Open on a chest or wardrobe
//! (`Container` with a piece), out of reach unless the player can reach it,
//! greyed on The Way Inn's chests that are only to look at. Picked, it is
//! clicked (`dungeon_map::BenchClicked`): the panel opens, walking up to it
//! first when too far (`open.rs`).

use bevy::prelude::*;
use shared::furniture::Piece;
use shared::protocol::LevelKind;

use super::state::in_reach;
use crate::common::{
    CurrentDungeon, FabCategory, FabChosen, FabIcon, FabItem, FabMenu, FabPart, FabState,
    SpotPosition, fab_slot,
};
use crate::dungeon_map::BenchClicked;
use crate::player::Player;

const USE: &str = "bench.use";
const OPEN: &str = "bench.open";

/// Whether the piece is one of the inn's, only to look at.
fn look_only(dungeon: &CurrentDungeon, piece: &Piece) -> bool {
    let inn = (dungeon.info.as_ref()).filter(|info| info.kind == LevelKind::Inn);
    inn.is_some_and(|info| shared::inn::look_only(info.index, piece))
}

/// Offers Use on a bench or rack and Open on a chest or wardrobe.
pub(super) fn offer_bench(
    mut menu: ResMut<FabMenu>,
    dungeon: Res<CurrentDungeon>,
    player: Single<&SpotPosition, With<Player>>,
) {
    let Some(target) = menu.target() else {
        return;
    };
    let FabPart::Piece(piece) = target.part else {
        return;
    };
    let (key, icon, label, slot) = if target.has(FabCategory::Bench) {
        (USE, "lorc/tinker", "Use", fab_slot::USE)
    } else if target.has(FabCategory::Container) {
        (OPEN, "skoll/open-chest", "Open", fab_slot::OPEN)
    } else {
        return;
    };
    let state = if look_only(&dungeon, &piece) {
        FabState::Unable("Only to look at".to_owned())
    } else if in_reach(player.0, &piece) {
        FabState::Ready
    } else {
        FabState::OutOfReach("Too far".to_owned())
    };
    let item = FabItem::new(key, FabIcon::Icon(icon), label, slot);
    menu.offer(item.with_state(state));
}

/// Use or Open picked: the piece clicked.
pub(super) fn take_chosen(
    mut chosen: MessageReader<FabChosen>,
    mut clicked: MessageWriter<BenchClicked>,
) {
    for chosen in chosen.read() {
        if chosen.key != USE && chosen.key != OPEN {
            continue;
        }
        if let FabPart::Piece(piece) = chosen.target.part {
            clicked.write(BenchClicked { piece });
        }
    }
}
