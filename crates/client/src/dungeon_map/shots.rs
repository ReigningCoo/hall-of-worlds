//! Shots and throws drawn in flight (ranged weapons plan PR 6): what flies
//! (an arrow, a bolt, shot, a thrown club) as its own model (`item_art`'s
//! `flying_pieces`) with its black outline, following its flight from the
//! server's `ShotNews` (`common::Shots`): point first, a thrown thing
//! spinning end over end, dropping to the floor over the last of a flight
//! that runs out of momentum. Seen only where the player sees, as tools on
//! benches are; once it stops, what is left lies as a pile (`ground`).
//! PR 7: a net or lasso holding someone drawn over them, and anything on a
//! line (nets, lassos, harpoons) with its line back to the thrower.

mod draw;
mod held;
mod lines;
mod models;
mod news;

pub(super) use draw::{DrawnShots, draw_shots};
pub(super) use lines::{DrawnLines, draw_lines};
pub(super) use models::ShotModels;
pub(super) use news::take_shots;
