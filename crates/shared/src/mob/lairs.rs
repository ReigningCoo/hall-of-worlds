//! Who lives in each kind of site (Bestiary plan PR 1): a row by site group
//! (`lairs.ron`: towns, farms, natural caves, rock caves, ruins and crypts,
//! castles and forts, towers, pyramids, everywhere else), each kind with a
//! weight, some kept to deep levels, large sites or basements. A planet's
//! `Roster` takes out the kinds that don't live on it.

use std::sync::LazyLock;

use serde::Deserialize;

use super::roster::Roster;
use crate::creature::CreatureKind;
use crate::poi::{Poi, PoiKind};
use crate::site::Site;

const BUILT_IN: &str = include_str!("lairs.ron");

/// Which level of a site, for who lives on it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Floor {
    /// The level's index, 0 the first.
    pub index: u32,
    /// How many levels the site has.
    pub levels: u32,
    /// Whether it is a building's basement.
    pub basement: bool,
}

impl Floor {
    /// Level `index` of `site`.
    pub fn of(site: &Site, index: u32) -> Self {
        Self {
            index,
            levels: site.levels(),
            basement: site.has_basement() && index + 1 == site.levels(),
        }
    }

    /// Level `index` where nothing else is known: as if it were the last,
    /// no basement (development areas, tests).
    pub fn plain(index: u32) -> Self {
        Self {
            index,
            levels: index + 1,
            basement: false,
        }
    }
}

/// Where a level's mobs are rolled for: the kind of site, which of its
/// levels, and its planet's roster.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Lair {
    pub site: PoiKind,
    pub floor: Floor,
    pub roster: Roster,
}

impl Lair {
    /// Level `floor` of `poi`'s site, on its planet.
    pub fn of(poi: &Poi, floor: Floor) -> Self {
        Self {
            site: poi.kind,
            floor,
            roster: poi.roster,
        }
    }

    /// Level `index` of a kind of site, with every kind about
    /// (`Floor::plain`, `Roster::EVERY`).
    pub fn plain(site: PoiKind, index: u32) -> Self {
        Self {
            site,
            floor: Floor::plain(index),
            roster: Roster::EVERY,
        }
    }

    /// Who may be found on this level, with weights: its row's kinds that
    /// may be on it and live on the planet (all that may be on it if none do).
    pub fn kinds(self) -> Vec<(CreatureKind, u64)> {
        (self.dwellers().into_iter())
            .map(|(kind, (_, weight))| (kind, weight))
            .collect()
    }

    /// As `kinds`, with the placed band each dweller is of, if any
    /// (`"bandits"`: `behaviour::Band::placed`). A kind may be in a row
    /// more than once, by band.
    pub fn dwellers(self) -> Vec<(CreatureKind, (Option<&'static str>, u64))> {
        let here: Vec<_> = (row(self.site).kinds.iter())
            .filter(|dweller| dweller.on(self.floor))
            .map(|dweller| (dweller.kind, (dweller.band.as_deref(), dweller.weight)))
            .collect();
        self.roster.filter(&here)
    }
}

/// One kind in a row.
#[derive(Clone, Debug, Deserialize)]
struct Dweller {
    kind: CreatureKind,
    weight: u64,
    /// Only on this level and deeper.
    #[serde(default)]
    from_level: u32,
    /// Only in sites of at least this many levels.
    #[serde(default)]
    min_levels: u32,
    /// Only in a basement.
    #[serde(default)]
    basement: bool,
    /// A placed band variant of its race (`"bandits"`), its own band on the
    /// site; none for the race's band of the site.
    #[serde(default)]
    band: Option<String>,
}

impl Dweller {
    fn on(&self, floor: Floor) -> bool {
        floor.index >= self.from_level
            && floor.levels >= self.min_levels
            && (floor.basement || !self.basement)
    }
}

/// A site group's row.
#[derive(Clone, Debug, Deserialize)]
struct Row {
    #[allow(dead_code)]
    name: String,
    /// The kinds of site it is for; none for everywhere else.
    sites: Vec<PoiKind>,
    kinds: Vec<Dweller>,
}

static ROWS: LazyLock<Vec<Row>> = LazyLock::new(|| {
    let rows: Vec<Row> =
        ron::from_str(BUILT_IN).unwrap_or_else(|error| panic!("the built-in lairs: {error}"));
    for site in PoiKind::ALL {
        let rows_for = rows.iter().filter(|row| row.sites.contains(&site)).count();
        assert!(rows_for <= 1, "{site:?} is in {rows_for} lair rows");
    }
    let elsewhere = rows.iter().filter(|row| row.sites.is_empty()).count();
    assert_eq!(elsewhere, 1, "the lairs need one row for everywhere else");
    for row in &rows {
        assert!(
            row.kinds.iter().any(|dweller| dweller.on(Floor::plain(0))),
            "lairs' {} has nobody on a first level",
            row.name
        );
    }
    rows
});

/// The row for a kind of site.
fn row(site: PoiKind) -> &'static Row {
    (ROWS.iter().find(|row| row.sites.contains(&site)))
        .or_else(|| ROWS.iter().find(|row| row.sites.is_empty()))
        .expect("checked when read")
}

/// What can be found in any site of a kind on a planet, with weights (what
/// quests ask to be slain): only kinds kept to no depth, size or basement,
/// as quests don't know a site's levels, so they never ask for one that
/// isn't there. Placed bands (bandits) are left out: a slay quest goes by
/// kind, and would count peaceful humans (the bandits' bounty is PR 5's).
pub fn who_lives_in(site: PoiKind, roster: Roster) -> Vec<(CreatureKind, u64)> {
    let all: Vec<_> = (row(site).kinds.iter())
        .filter(|dweller| dweller.on(Floor::plain(0)) && dweller.band.is_none())
        .map(|dweller| (dweller.kind, dweller.weight))
        .collect();
    roster.filter(&all)
}

#[cfg(test)]
#[path = "lairs_tests.rs"]
mod tests;
