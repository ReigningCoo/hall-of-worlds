//! Footwear wearing as its wearer walks (durability plan PR 4): after each
//! step or move into another cell, by the ground there (`shared::durability`'s
//! `Ground`): a site's or the wilderness's cell, caves' and crypts' floors
//! rough; the Hall's marble as bare floor; a world map step as 16 cells of
//! bare ground.

use shared::durability::{Ground, WORLD_MAP_CELLS};
use shared::poi::PoiKind;

use crate::connections::Client;

/// Whether a site's floors are rough stone: caves, ruins and crypts.
fn rough(kind: PoiKind) -> bool {
    use PoiKind::*;
    matches!(
        kind,
        Ruins
            | GrassyCave
            | EarthCave
            | RockCave
            | IceCave
            | Crypt
            | MossyCrypt
            | BloodyCrypt
            | Mausoleum
    )
}

impl Client {
    /// After a step or move from `from` on `map` that was `taken` (stayed,
    /// cost): what moving ends (`walked`), and the footwear's wear.
    pub(in crate::connections) fn walked_on(
        &mut self,
        from: (i64, i64),
        map: u32,
        tick: u64,
        (stayed, cost): (bool, u32),
    ) -> (bool, u32) {
        self.walked(from, tick);
        (self.wear_footwear(from, map) && stayed, cost)
    }

    /// After a step or move from `from` on `map`: the footwear worn wears
    /// for the cell walked into. `false` if the client has gone.
    fn wear_footwear(&mut self, from: (i64, i64), map: u32) -> bool {
        let to = self.standing();
        if to == from || map != self.map {
            return true;
        }
        let (ground, cells) = match &self.visit {
            Some(visit) => {
                let rough = visit.site().is_some_and(|site| rough(site.kind()));
                (Ground::of(visit.cells().cell(to.0, to.1), rough), 1)
            }
            None if self.character.hall.is_some() => (Ground::Bare, 1),
            None => (Ground::Bare, WORLD_MAP_CELLS),
        };
        let owed = &mut self.activity.wear_owed;
        let worn = self.inventory.walk_wear(owed, ground, cells);
        self.unsaved |= worn.changed;
        !worn.seen || self.send_inventory()
    }
}
