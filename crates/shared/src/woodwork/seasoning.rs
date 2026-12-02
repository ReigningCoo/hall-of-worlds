//! Seasoning (owner, woodwork plan): wood from a player's own logs is green
//! and seasons on world time by its thickness; shop planks are seasoned.
//! Green wood is best for riving, shaving and turning; joinery, casks and
//! bows are worse from it. Logs and pieces keep the game day they were cut
//! (`LogForm::green_day`, `WoodCut::green_day`); whether one is still green
//! is worked out from the world's clock, never saved.

use super::WoodCut;
use crate::item::{Item, MadeAt};

/// Game minutes in a game day.
pub const DAY_MINUTES: u64 = 24 * 60;

/// Millimetres of thickness that season in a game day (Claude's first
/// guess: a plank 5 days, a stave 8, a log 60).
pub const MM_A_DAY: u64 = 5;

/// A log's thickness: 30 cm across (`woodcutting::LOG_CM3`'s).
pub const LOG_MM: u32 = 300;

/// The game day of a world's game minute.
pub fn game_day(minute: u64) -> u64 {
    minute / DAY_MINUTES
}

/// The game day an item was made on, when it says: green wood's.
pub fn made_day(made_at: Option<MadeAt>) -> Option<u64> {
    made_at.map(|made| game_day(made.minute))
}

/// How many game days wood `thickness_mm` thick takes to season (at least 1).
pub fn season_days(thickness_mm: u32) -> u64 {
    u64::from(thickness_mm).div_ceil(MM_A_DAY).max(1)
}

/// Whether wood cut on `green_day` (none: seasoned) and `thickness_mm` thick
/// is still green on game day `today`.
pub fn is_green(green_day: Option<u64>, thickness_mm: u32, today: u64) -> bool {
    green_day.is_some_and(|cut| today < cut + season_days(thickness_mm))
}

impl WoodCut {
    /// Whether this piece is still green on game day `today`.
    pub fn is_green(&self, today: u64) -> bool {
        is_green(self.green_day, self.blank.thickness_mm(), today)
    }
}

impl Item {
    /// Whether this log or piece of wood stock is still green on game day
    /// `today`; seasoned for anything else, and for stock without a cut.
    pub fn is_green_wood(&self, today: u64) -> bool {
        if let Some(log) = self.log() {
            return is_green(log.green_day, LOG_MM, today);
        }
        self.wood_cut().is_some_and(|cut| cut.is_green(today))
    }

    /// The cut of a piece of wood stock: its own, or a Board for a plank
    /// without one (shop planks, older saves). `None` for anything else.
    pub fn wood_cut(&self) -> Option<WoodCut> {
        let stock = self.stock()?;
        (stock.stock == crate::stock::Stock::Plank).then(|| stock.wood.unwrap_or_default())
    }
}
