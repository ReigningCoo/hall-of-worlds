//! Which cells have the sky over them, for radiance's daylight
//! (`radiance_floors::Daylight`).

use crate::common::CurrentDungeon;
use crate::dungeon_map::liquid::LooksLiquid;
use shared::dungeon::Cell;
use shared::poi::PoiKind;

/// Whether the level is all in the open apart from its buildings (farms,
/// herbalists' and stilt huts), so its water and lava are too.
pub(in crate::dungeon_map) fn open_air(dungeon: &CurrentDungeon) -> bool {
    dungeon.info.as_ref().is_some_and(|info| {
        matches!(
            info.kind.poi(),
            Some(
                PoiKind::Farm | PoiKind::HerbalistHut | PoiKind::StiltHut | PoiKind::GreenStiltHut
            )
        )
    })
}

/// Whether a cell has the sky over it. `open_air` says water and lava do too,
/// in places that are all in the open apart from their buildings; underground,
/// they don't.
pub(in crate::dungeon_map) fn under_sky(cell: Cell, open_air: bool) -> bool {
    cell.is_outside() || (open_air && cell.looks_liquid())
}

/// Whether something standing on `cells` has the sky over any of it.
pub(crate) fn sky_over(dungeon: &CurrentDungeon, cells: &[(i64, i64)]) -> bool {
    let air = open_air(dungeon);
    (cells.iter()).any(|&(x, y)| under_sky(dungeon.level.cell(x, y), air))
}

/// Whether the sun or moon can shine in at a cell: under the sky, or the air
/// beside an upper floor.
pub(in crate::dungeon_map) fn open_to_sky(cell: Cell, open_air: bool) -> bool {
    cell == Cell::Air || under_sky(cell, open_air)
}
