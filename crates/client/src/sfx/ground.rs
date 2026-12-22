//! What a footstep sounds like by the ground under it (sound effects plan
//! PR 4): a key under `step.` for each kind of ground, snow over all of them.

use shared::dungeon::Cell;
use shared::protocol::LevelKind;

use crate::common::CurrentDungeon;

/// The key a step on `cell` plays by: `rough` for a cave's, a ruin's or a
/// crypt's floors, `snow` where snow lies.
pub(super) fn ground_key(cell: Cell, rough: bool, snow: bool) -> &'static str {
    if snow {
        return "step.snow";
    }
    match cell {
        Cell::Grass | Cell::Garden | Cell::Field | Cell::FieldGate | Cell::HerbBed => "step.grass",
        Cell::Mud => "step.mud",
        Cell::Ice => "step.ice",
        cell if cell.is_wet() => "step.water",
        Cell::WoodenBoards | Cell::Bridge => "step.wood",
        Cell::Cobblestone | Cell::Flagstones | Cell::DressedStone | Cell::WorldGate => "step.stone",
        Cell::GravelTrack => "step.gravel",
        Cell::DirtTrack | Cell::Ground | Cell::CoveredGround => "step.dirt",
        Cell::Floor | Cell::Door | Cell::SecretDoor | Cell::Hole if rough => "step.stone.rough",
        _ => "step.floor",
    }
}

/// Whether the level's floors are rough stone: caves, ruins and crypts
/// (`PoiKind::rough_floors`, as footwear wears).
pub(super) fn is_rough(dungeon: &CurrentDungeon) -> bool {
    (dungeon.info.as_ref())
        .is_some_and(|info| matches!(info.kind, LevelKind::Poi(kind) if kind.rough_floors()))
}

/// The key a step at `cell` of the level plays by.
pub(super) fn step_key(dungeon: &CurrentDungeon, cell: (i64, i64), snow: bool) -> &'static str {
    let rough = is_rough(dungeon);
    ground_key(dungeon.level.cell(cell.0, cell.1), rough, snow)
}
