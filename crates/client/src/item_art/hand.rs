//! Hands: where a hand's palm, fingers and thumb lie, open or closed round what is
//! held. The bare hand (`body/person/hand.rs`), gloves and gauntlets (`armour/hands`)
//! are all built along these same lines, so whatever is worn closes with the hand.

mod axes;
mod digit;
mod ends;
mod grip;
mod shape;

pub(in crate::item_art) use axes::{Axes, across};
pub(in crate::item_art) use digit::Digit;
pub(in crate::item_art) use ends::Ends;
pub(in crate::item_art) use grip::{Grip, Grips};
pub(in crate::item_art) use shape::Shape;

#[cfg(test)]
mod tests;
