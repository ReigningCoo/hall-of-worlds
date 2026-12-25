//! What ground a piece of furniture stands over, for the dark patches under it
//! (`ground_shade`).

use bevy::prelude::*;
use shared::dungeon::Level;
use shared::furniture::{Furniture, Piece};

use super::frame::Frame;
use super::parts_of;
use crate::common::DrawOrigin;

/// A part whose foot is at most this high stands on the floor, in world
/// units.
const ON_FLOOR: f32 = 0.5;

/// The ground (`x`, `z`, in world units) under the whole of `piece`, and under
/// each part of it that stands on the floor; `None` for a piece drawn with
/// decor (`decor`), which has no parts.
pub(in crate::dungeon_map) fn floor_boxes(
    level: &Level,
    piece: &Piece,
    origin: DrawOrigin,
) -> Option<(Rect, Vec<Rect>)> {
    if piece.furniture == Furniture::Astrolabe {
        let ground = crate::astrolabe::ground(piece, origin);
        return Some((ground, vec![ground]));
    }
    let (parts, _) = parts_of(level, piece);
    let frame = Frame::of(piece, origin);
    let under =
        |low: Vec3, high: Vec3| Rect::from_corners(frame.place(low).xz(), frame.place(high).xz());
    let whole = (parts.iter())
        .map(|part| under(part.low, part.high))
        .reduce(|all, part| all.union(part))?;
    let standing = (parts.iter())
        .filter(|part| part.low.y <= ON_FLOOR)
        .map(|part| under(part.low, part.high))
        .collect();
    Some((whole, standing))
}

#[cfg(test)]
mod tests;
