//! Rows of keeled scales down each side of a dragon's crest, along its neck and back.

use super::super::details::on_both;
use super::super::reptiles::scutes::keeled;
use super::super::{Skin, Triangle};
use super::ridge::{On, Place};

/// How far round from the top each row on the left is, in degrees, and how big its
/// scales are.
const ROWS: [(f32, f32); 3] = [(17.0, 0.8), (38.0, 0.7), (60.0, 0.55)];

pub(super) fn build(line: &[Place], skin: &Skin) -> Vec<Triangle> {
    let mut left = Vec::new();
    for place in line.iter().filter(|place| place.on != On::Tail) {
        // The neck is narrower.
        let rows = if place.on == On::Neck { 2 } else { ROWS.len() };
        for (turn, size) in &ROWS[..rows] {
            let (on, out) = place.round(skin, *turn);
            left.extend(keeled(on, out, place.ahead, place.step, *size));
        }
    }
    on_both(left)
}
