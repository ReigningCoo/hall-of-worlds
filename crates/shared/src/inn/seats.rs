//! Every seat on the inn's ground floor and the table it belongs to (inn
//! folk plan PR 1), for the server's patrons: a chair is one seat, a bench
//! a seat a cell. A seat belongs to whatever it faces: the table (or games
//! table, standing barrel) in front of it, a bar stool to the run of
//! counter before it, an armchair to the fireplace it faces a cell away.
//! Worked out from the furniture (`furnish::pieces`), so it follows the
//! layout.

use super::{GROUND, furnish, rooms};
use crate::door::Side;
use crate::furniture::{Furniture, Piece};

/// How far a seat looks ahead for what it belongs to: an armchair stands a
/// cell back from its fire.
const REACH: i64 = 2;

/// One seat: its cell, the way someone on it faces, and its table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Seat {
    pub at: (i64, i64),
    pub facing: Side,
    /// Which table it belongs to, numbered from 0 in the order the tables
    /// are first met; seats with the same number sit together.
    pub table: usize,
}

/// Every ground floor seat, in the furniture's order (a table's seats
/// together).
pub fn seats() -> Vec<Seat> {
    seats_and_tables().0
}

/// Every ground floor seat, and the piece each table number stands for (a
/// table, games table, barrel, run of counter or fire).
pub(super) fn seats_and_tables() -> (Vec<Seat>, Vec<Piece>) {
    let pieces = furnish::pieces(GROUND, &rooms(GROUND));
    let mut tables: Vec<usize> = Vec::new();
    let mut seats = Vec::new();
    for piece in &pieces {
        if !is_seat(piece.furniture) {
            continue;
        }
        for at in piece.cells() {
            let Some(anchor) = faced(&pieces, at, piece.facing) else {
                continue;
            };
            let table = match tables.iter().position(|&t| t == anchor) {
                Some(table) => table,
                None => {
                    tables.push(anchor);
                    tables.len() - 1
                }
            };
            seats.push(Seat {
                at,
                facing: piece.facing,
                table,
            });
        }
    }
    let tables = tables.into_iter().map(|anchor| pieces[anchor]).collect();
    (seats, tables)
}

fn is_seat(furniture: Furniture) -> bool {
    matches!(furniture, Furniture::Chair { .. } | Furniture::Bench { .. })
}

/// What a seat at `at` facing `facing` belongs to: the index of the first
/// piece within `REACH` cells ahead that is sat at.
fn faced(pieces: &[Piece], at: (i64, i64), facing: Side) -> Option<usize> {
    let mut cell = at;
    for _ in 0..REACH {
        cell = facing.beside(cell);
        let found = (pieces.iter()).position(|p| p.covers(cell) && is_sat_at(p.furniture));
        if found.is_some() {
            return found;
        }
    }
    None
}

/// Whether a seat may belong to it.
fn is_sat_at(furniture: Furniture) -> bool {
    match furniture {
        Furniture::BarCounter { counter } => counter.is_counter(),
        Furniture::GamesTable { .. } | Furniture::Barrel { .. } | Furniture::Fireplace { .. } => {
            true
        }
        _ => furniture.is_table(),
    }
}

#[cfg(test)]
mod tests;
