//! Mess left by patrons (inn folk plan PR 3): now and then one getting up
//! from its seat leaves crumbs or a spill on a free floor cell beside it
//! (`shared::inn::MessMark`); the cleaners clear it (`cleaner.rs`). Kept
//! with the folk, never saved, and sent whole to everyone on the floor when
//! it changes (`tidy.rs`).

use shared::dungeon::Cell;
use shared::inn::{MessKind, MessMark};

use super::Folk;
use crate::entities::Population;

/// One in this many patrons getting up leaves a mess.
const ONE_IN: u64 = 2;
/// Most marks on a floor at once: past this, none are left.
pub(super) const MOST: usize = 40;
/// Spills out of every 10 marks; the rest are crumbs.
const SPILLS_IN_TEN: u64 = 4;
const MESS: i64 = 61;

impl Folk {
    /// A patron gets up from `seat`: sometimes it leaves a mess beside it.
    pub(super) fn leave_mess(&mut self, population: &Population, seat: usize, tick: u64) {
        let roll = self.roll(MESS, tick.wrapping_add(seat as u64 * 7919));
        if !roll.is_multiple_of(ONE_IN) || self.tidy.mess.len() >= MOST {
            return;
        }
        let level = population.level();
        let (x, y) = self.seats[seat].at;
        let room = level.room(x, y);
        let cells: Vec<(i64, i64)> = (-1..=1)
            .flat_map(|dy| (-1..=1).map(move |dx| (x + dx, y + dy)))
            .filter(|&(cx, cy)| {
                level.cell(cx, cy) == Cell::Floor
                    && level.furniture_at(cx, cy).is_none()
                    && level.room(cx, cy) == room
            })
            .filter(|&at| self.tidy.mess.iter().all(|mark| mark.at != at))
            .collect();
        if cells.is_empty() {
            return;
        }
        let at = cells[(roll / ONE_IN % cells.len() as u64) as usize];
        let kind = if roll / 100 % 10 < SPILLS_IN_TEN {
            MessKind::Spill
        } else {
            MessKind::Crumbs
        };
        let look = (roll >> 16) as u16;
        self.tidy.mess.push(MessMark { at, kind, look });
        self.messed(tick);
    }

    /// A cleaner has cleared `cell`: its mess is gone, and anything lying
    /// there is taken away (`tidy.rs`).
    pub(super) fn clear_at(&mut self, cell: (i64, i64), tick: u64) {
        let before = self.tidy.mess.len();
        self.tidy.mess.retain(|mark| mark.at != cell);
        if self.tidy.mess.len() != before {
            self.messed(tick);
        }
        self.tidy.cleared.push(cell);
    }

    /// The mess changed: everyone on the floor is told again.
    fn messed(&mut self, tick: u64) {
        self.tidy.version = (self.tidy.version + 1).max(tick);
    }
}
