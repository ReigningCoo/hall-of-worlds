//! What a player's stay on a level says of itself (`Visit`): where they are,
//! what site it is, what they can see from there, and what is saved of it.

use shared::creature::Size;
use shared::dungeon::Sight;
use shared::movement::{Gait, LevelMove, move_on_level};
use shared::poi::Poi;
use shared::site::Site;
use shared::spot::{CELL_SPAN, Spot};

use super::{Place, Visit};
use crate::storage::{SiteId, VisitSave};

impl Visit {
    /// The cell the player is in on the level: what cell rules go by.
    pub(crate) fn position(&self) -> (i64, i64) {
        self.position.cell()
    }

    /// Where exactly the player is on the level, in units.
    pub(crate) fn spot(&self) -> Spot {
        self.position
    }

    /// The ground kept level here: the wilderness's cutouts in its window.
    #[cfg(test)]
    pub(crate) fn flats(&self) -> Vec<shared::movement::FlatGround> {
        self.place.flats()
    }

    /// How a move from here to `to` goes, if someone with this `gait` may take
    /// it (`movement::move_on_level`: a good swimmer swims water instead of
    /// jumping it).
    pub(crate) fn landing(&self, to: Spot, gait: Gait, size: Size) -> Option<LevelMove> {
        move_on_level(&self.level.level, size, gait, self.position, to)
    }

    /// The stairs the player stands on (`Spot::stands_on`), if any.
    pub(crate) fn stairs_underfoot(&self) -> Option<&shared::site::Stairs> {
        let stairs = self.level.stairs.iter();
        stairs
            .into_iter()
            .find(|s| self.position.stands_on((s.x, s.y)))
    }

    /// Which level of the site it is.
    pub(crate) fn index(&self) -> u32 {
        self.index
    }

    /// Whose mobs are about the player: the level's, or in the wilderness their
    /// live area's.
    pub(crate) fn population(&self) -> (SiteId, u32) {
        if self.is_wilderness() {
            (self.id, self.wild_area)
        } else {
            (self.id, self.index)
        }
    }

    /// The wilderness's live area the player is in.
    pub(crate) fn wild_area(&self) -> u32 {
        self.wild_area
    }

    pub(crate) fn set_wild_area(&mut self, area: u32) {
        self.wild_area = area;
    }

    /// Which site it is, for the debug API.
    #[cfg(feature = "debug-api")]
    pub(crate) fn site_id(&self) -> SiteId {
        self.id
    }

    /// The level's cells as the server has them (for reach, and the debug API).
    pub(crate) fn cells(&self) -> &shared::dungeon::Level {
        &self.level.level
    }

    /// Whether something at this cell can be seen from where the player is.
    pub(crate) fn can_see(&mut self, x: i64, y: i64) -> bool {
        if self.view_from != Some(self.position()) {
            let (from_x, from_y) = self.position();
            let level = &self.level.level;
            self.view = Sight::new(level);
            self.view.add_view(level, from_x, from_y, self.reach());
            self.view_from = Some(self.position());
        }
        self.view.is_seen(x, y)
    }

    /// The player has turned: what they see is to be worked out again.
    pub(crate) fn turn(&mut self) {
        self.turned = true;
    }

    /// Whether they have turned since it was.
    pub(crate) fn has_turned(&self) -> bool {
        self.turned
    }

    /// Which site it is.
    pub(crate) fn id(&self) -> SiteId {
        self.id
    }

    /// The poi it is behind, if a site's.
    pub(crate) fn poi(&self) -> Option<&Poi> {
        match &self.place {
            Place::Site { poi, .. } => Some(poi),
            Place::Wilderness { .. } => None,
        }
    }

    /// Its site, if a site's.
    pub(crate) fn site(&self) -> Option<&Site> {
        match &self.place {
            Place::Site { site, .. } => Some(site),
            Place::Wilderness { .. } => None,
        }
    }

    /// Whether it is in the wilderness.
    pub(crate) fn is_wilderness(&self) -> bool {
        matches!(self.place, Place::Wilderness { .. })
    }

    /// Where a cell's column is kept (remembered, changed): where it is round
    /// the planet in the wilderness (see `wild`), else itself.
    pub(crate) fn kept_at(&self, x: i64) -> i64 {
        self.wraps_at().map_or(x, |width| x.rem_euclid(width))
    }

    /// Whether a cell is another map's too, or a poi's cutout in the
    /// wilderness (see `sight::learnt_elsewhere`).
    pub(super) fn shares(&self, x: i64, y: i64) -> bool {
        let inside = |(min_x, min_y, width, height): (i64, i64, i64, i64)| {
            (min_x..min_x + width).contains(&x) && (min_y..min_y + height).contains(&y)
        };
        self.mirrors.iter().any(|mirror| inside(mirror.bounds))
            || match &self.place {
                Place::Wilderness { cutouts, .. } => cutouts.iter().any(|c| inside(c.bounds)),
                Place::Site { .. } => false,
            }
    }

    /// Where its cells wrap round the planet: the wilderness's width.
    pub(crate) fn wraps_at(&self) -> Option<i64> {
        match self.place {
            Place::Wilderness { width, .. } => Some(width),
            Place::Site { .. } => None,
        }
    }

    /// Where someone at `spot` on the same map is as this player counts it: in the
    /// wilderness, on the copy of the planet nearest them.
    pub(crate) fn near_side(&self, spot: Spot) -> Spot {
        let Some(width) = self.wraps_at() else {
            return spot;
        };
        let across = spot.cell().0 - self.position().0;
        let laps = (across + width / 2).div_euclid(width);
        spot.offset(-laps * width * CELL_SPAN, 0)
    }

    /// Whether they came into the site from the wilderness.
    pub(crate) fn came_from_wilderness(&self) -> bool {
        matches!(
            self.place,
            Place::Site {
                from_wilderness: true,
                ..
            }
        )
    }

    /// What is saved with the character.
    pub(crate) fn save(&self) -> VisitSave {
        VisitSave {
            site: self.id,
            level: self.index,
            position: self.position,
            from_wilderness: self.came_from_wilderness(),
        }
    }
}
