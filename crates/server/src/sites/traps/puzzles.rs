//! Puzzle traps placed across a whole site (trap puzzles plan PR 3): a site
//! that can have puzzles (`shared::trap::has_puzzles`) has every floor's
//! locks and traps placed together the first time any floor is used, then
//! `shared::trap::place_puzzles` turns some deeper traps into puzzle traps
//! with parts perhaps on other floors. A site some of whose floors were
//! placed before (an older save) goes on floor by floor, with no puzzles.

use std::collections::BTreeSet;

use shared::mob::Floor;
use shared::poi::Poi;
use shared::site::{Exit, MadeLevels, Site, SiteLevel};
use shared::trap::{PuzzleFloor, SetTrap, TrapSite, has_puzzles, place_puzzles};

use super::{locked_doors, place_level};
use crate::ServerWorld;
use crate::storage::SiteId;

/// Whether site `id` gets every floor's traps at once now: it can have
/// puzzles, has more than one floor, and none placed yet.
pub(super) fn whole_site(
    world: &mut ServerWorld,
    (id, trap_site): (SiteId, TrapSite),
    site: &Site,
) -> bool {
    has_puzzles(trap_site)
        && site.levels() > 1
        && !(world.site(id).levels.values()).any(|level| level.traps.is_some())
}

/// Places every floor's locks and traps, `index`'s as `site_level` has it
/// (with players' changes), the rest as generated with theirs, then the
/// puzzles across them.
pub(super) fn place_site(
    world: &mut ServerWorld,
    (id, poi, made): (SiteId, &Poi, &MadeLevels),
    (trap_site, index): (TrapSite, u32),
    site_level: &SiteLevel,
) {
    let site = made.site();
    let mut levels = Vec::new();
    let mut makers = Vec::new();
    for other in 0..site.levels() {
        let level = match other == index {
            true => site_level.clone(),
            false => with_changes(world, (id, other), made),
        };
        let floor = Floor::of(site, other);
        crate::sites::ensure_locks(world, (id, poi), floor, &level);
        makers.push(place_level(world, (id, poi, trap_site), floor, &level));
        levels.push(level);
    }
    let locked: Vec<BTreeSet<(i64, i64)>> = (0..site.levels())
        .map(|other| locked_doors(&world.site(id).levels[&other]))
        .collect();
    let floors: Vec<PuzzleFloor> = (levels.iter().enumerate())
        .map(|(other, level)| PuzzleFloor {
            index: other as u32,
            level: &level.level,
            stairs: &level.stairs,
            entrance: (other == 0).then(|| level.arrive(Exit::WorldMap)),
            locked: &locked[other],
            makers: makers[other],
        })
        .collect();
    let mut traps: Vec<Vec<SetTrap>> = (0..site.levels())
        .map(|other| {
            let saved = world.site_mut(id).levels.entry(other).or_default();
            saved.traps.take().unwrap_or_default()
        })
        .collect();
    place_puzzles(poi.seed, trap_site, &floors, &mut traps);
    for (other, traps) in traps.into_iter().enumerate() {
        world
            .site_mut(id)
            .levels
            .entry(other as u32)
            .or_default()
            .traps = Some(traps);
    }
}

/// Level `index` of a site with players' changes to its cells.
fn with_changes(
    world: &mut ServerWorld,
    (id, index): (SiteId, u32),
    made: &MadeLevels,
) -> SiteLevel {
    let mut level = made.level(index).clone();
    if let Some(saved) = world.site(id).levels.get(&index) {
        for (&(x, y), &cell) in &saved.changes {
            level.level.set(x, y, cell);
        }
    }
    level
}
