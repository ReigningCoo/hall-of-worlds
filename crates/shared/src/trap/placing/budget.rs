//! How many traps a level gets on the ground and walls: a few by the kind of
//! site, one more for each kobold (the trap-makers) and one for every three
//! other trap-setters (goblins, orcs, lizardfolk), within what its size
//! allows. First guesses, for the owner to check in play.

use super::Denizen;
use crate::creature::CreatureKind;
use crate::dungeon::Level;
use crate::poi::PoiKind;

/// The most ground and wall traps one level gets (doors and chests apart).
pub const MOST_TRAPS: usize = 10;
/// At most one ground or wall trap for this many walkable cells.
pub const CELLS_PER_TRAP: usize = 30;

/// What a level belongs to, for its traps.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrapSite {
    /// A poi's site, by its kind.
    Poi(PoiKind),
    /// A quest's own dungeon (its cellar).
    QuestDungeon,
}

/// The traps a level of `site` gets whoever lives there, or `None` for a
/// place that never has any (towns, farms, herbalists' huts, oases: The Way
/// Inn isn't a poi, and the server gives it none).
pub fn base_traps(site: TrapSite) -> Option<usize> {
    use PoiKind::*;
    let TrapSite::Poi(kind) = site else {
        return Some(2);
    };
    match kind {
        _ if kind.is_town() => None,
        Farm | HerbalistHut | Oasis => None,
        Ruins | GrassyCave | EarthCave | RockCave | IceCave | Boulders => Some(2),
        Castle | Fort | StoneTower | WoodenTower => Some(2),
        Crypt | MossyCrypt | BloodyCrypt | Mausoleum | StonePyramid | SandPyramid => Some(2),
        _ => Some(1),
    }
}

/// Whether a kind of creature sets traps: kobolds most of all.
fn sets_traps(kind: CreatureKind) -> bool {
    matches!(
        kind,
        CreatureKind::Goblin | CreatureKind::Orc | CreatureKind::Lizardfolk
    )
}

/// Whether any kobolds live here: their traps are better, more often
/// poisoned, and on more doors and chests.
pub(super) fn makers_present(denizens: &[Denizen]) -> bool {
    denizens.iter().any(|d| d.kind == CreatureKind::Kobold)
}

/// How many ground and wall traps level `level` of `site` gets with these
/// denizens: 0 where `base_traps` is `None`.
pub fn trap_count(site: TrapSite, level: &Level, denizens: &[Denizen]) -> usize {
    let Some(base) = base_traps(site) else {
        return 0;
    };
    let kobolds = denizens
        .iter()
        .filter(|d| d.kind == CreatureKind::Kobold)
        .count();
    let others = denizens.iter().filter(|d| sets_traps(d.kind)).count();
    let (min_x, min_y, width, height) = level.bounds();
    let walkable = (min_y..min_y + height)
        .flat_map(|y| (min_x..min_x + width).map(move |x| (x, y)))
        .filter(|&(x, y)| level.is_walkable(x, y))
        .count();
    (base + kobolds + others / 3)
        .min(walkable / CELLS_PER_TRAP)
        .min(MOST_TRAPS)
}
