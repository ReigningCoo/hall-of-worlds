//! Shots and throws drawn in flight (ranged weapons plan PR 6): what flies
//! (an arrow, a bolt, shot, a thrown club) as its own model (`item_art`'s
//! `flying_pieces`) with its black outline, following its flight from the
//! server's `ShotNews` (`common::Shots`): point first, a thrown thing
//! spinning end over end, dropping to the floor over the last of a flight
//! that runs out of momentum. Seen only where the player sees, as tools on
//! benches are; once it stops, what is left lies as a pile (`ground`).

mod draw;
mod models;
mod news;

pub(super) use draw::{DrawnShots, draw_shots};
pub(super) use models::ShotModels;
pub(super) use news::take_shots;
