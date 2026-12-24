//! Each kind's own shape: its plates, and its head and what is on it.

use shared::body::Layout;

use super::{Kind, Made, Sizes};

mod ant;
mod beetle;
mod centipede;
mod scorpion;
mod spider;

/// Its body without its legs; a taur's without a head.
pub(super) fn build(layout: &Layout) -> Made {
    let sizes = Sizes::of(layout);
    let mut made = match Kind::of(layout) {
        Kind::Ant => ant::build(layout, &sizes),
        Kind::Beetle => beetle::build(layout, &sizes),
        Kind::Centipede => centipede::build(layout, &sizes),
        Kind::Scorpion => scorpion::build(layout, &sizes),
        Kind::Spider => spider::build(layout, &sizes),
    };
    super::tail::build(&mut made, layout);
    made
}

/// How far the highest of its back (or its head, a soldier ant's) is above its middle.
pub(super) fn back(layout: &Layout, sizes: &Sizes) -> f32 {
    let share = match Kind::of(layout) {
        Kind::Ant => 1.3 * ant::stout(sizes),
        Kind::Beetle => 1.12 + 0.75 * layout.parts.coat_length as f32 / sizes.deep,
        Kind::Centipede => 1.0,
        Kind::Scorpion => 1.04,
        Kind::Spider => 1.7,
    };
    let head = match (Kind::of(layout), sizes.head) {
        (Kind::Ant, Some((middle, half))) => middle.y + half.y * 1.02 - sizes.base.y,
        _ => 0.0,
    };
    head.max(sizes.deep * share)
}
