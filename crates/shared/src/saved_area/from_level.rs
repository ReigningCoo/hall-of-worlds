//! A generated level written down as a `SavedLevel`.

use super::SavedLevel;
use super::heights::heights_text;
use super::legend::cell_mark;
use super::rooms::rooms_of;
use crate::relief::Relief;
use crate::site::SiteLevel;

impl SavedLevel {
    /// `site_level` as it is, with `relief` its ground's heights (none for
    /// flat ground). No things or mobs: the server adds those. Transient
    /// state is left out: spell fog, the weather's fog and snow, and
    /// campfires (kept in `things` instead, where the server sets them from).
    pub fn from_site_level(site_level: &SiteLevel, relief: Option<&Relief>) -> Self {
        let level = &site_level.level;
        let (min_x, min_y, width, height) = level.bounds();
        let cells = (min_y..min_y + height)
            .map(|y| {
                (min_x..min_x + width)
                    .map(|x| cell_mark(level.cell(x, y)))
                    .collect()
            })
            .collect();
        let mut furniture: Vec<_> = level.furniture().copied().collect();
        furniture.extend(level.furniture_on_top().copied());
        Self {
            bounds: level.bounds(),
            legend: Default::default(),
            cells,
            rooms: rooms_of(level),
            heights: relief.map(heights_text),
            natural_walls: level.natural_walls(),
            stairs: site_level.stairs.clone(),
            entrance: site_level.entrance,
            buildings: site_level.buildings.clone(),
            fields: site_level.fields.clone(),
            walls: site_level.walls.clone(),
            swings: level.swings().collect(),
            locked: level.locked_doors().collect(),
            furniture,
            decor: level.decor().copied().collect(),
            herbs: level.herbs().map(|(at, p)| (at, p.clone())).collect(),
            fruit: level
                .fruit_plants()
                .map(|(at, p)| (at, p.clone()))
                .collect(),
            vegetables: level
                .vegetable_plants()
                .map(|(at, p)| (at, p.clone()))
                .collect(),
            fungi: level.kept_fungi().map(|(at, p)| (at, p.clone())).collect(),
            tree_kinds: level.tree_kinds().collect(),
            felled: level.felled_trees().collect(),
            things: Default::default(),
            mobs: Vec::new(),
        }
    }
}
