//! Which cells a wyrm lies over, longer than it is wide: it is only sunk in water that
//! all of it is in, or its fore part would go through the bank.

/// How far its fore and hind parts go from its middle, in cells.
const EITHER_WAY: f32 = 2.0;

/// The cells under its middle, its fore part and its hind part, facing `angle` in `cell`.
pub(in crate::animation) fn along([x, y]: [i64; 2], angle: f32) -> [[i64; 2]; 3] {
    let off = |by: f32| {
        [
            x + (angle.sin() * by).round() as i64,
            y + (angle.cos() * by).round() as i64,
        ]
    };
    [[x, y], off(EITHER_WAY), off(-EITHER_WAY)]
}
