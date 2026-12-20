//! Clumps, as in Ghost of Tsushima's grass: each cell has a few centres from a
//! hash of the cell, and every blade belongs to the nearest one round it,
//! sharing its height, lean and shade, so a field grows in tussocks rather
//! than as an even carpet.

use shared::rng::Seed;

/// For each cell's clumps.
const CLUMPS: Seed = Seed::new(0x636c_756d_7073);

/// Clump centres in a cell.
pub(super) const PER_CELL: usize = 3;

/// One clump: where it is (cells from its cell's middle), and what its blades
/// share.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Clump {
    pub at: (f32, f32),
    /// Its blades' height against the field's, 0.7 to 1.3.
    pub height: f32,
    /// Which way its blades lean, in radians.
    pub lean: f32,
    /// How much darker (below 1) or lighter its blades are.
    pub shade: f32,
}

/// The clumps of cell `(x, y)`.
pub(super) fn clumps_of(x: i64, y: i64) -> [Clump; PER_CELL] {
    let mut rng = Seed::new(CLUMPS.at(&[x, y])).rng();
    std::array::from_fn(|_| Clump {
        at: (
            rng.range_f64(-0.5, 0.5) as f32,
            rng.range_f64(-0.5, 0.5) as f32,
        ),
        height: rng.range_f64(0.7, 1.3) as f32,
        lean: rng.range_f64(0.0, std::f64::consts::TAU) as f32,
        shade: rng.range_f64(0.82, 1.12) as f32,
    })
}

/// The clump nearest a blade at `offset` from the middle of cell `(x, y)`,
/// among its own cell's and those round it (`clumps`, as `clumps_of` or kept
/// from it), so clumps run across cells.
pub(super) fn nearest_clump(
    clumps: impl Fn(i64, i64) -> [Clump; PER_CELL],
    (x, y): (i64, i64),
    offset: (f32, f32),
) -> Clump {
    let mut best: Option<(f32, Clump)> = None;
    for dy in -1..=1 {
        for dx in -1..=1 {
            for clump in clumps(x + dx, y + dy) {
                let ax = clump.at.0 + dx as f32 - offset.0;
                let ay = clump.at.1 + dy as f32 - offset.1;
                let far = ax * ax + ay * ay;
                if best.is_none_or(|(was, _)| far < was) {
                    best = Some((far, clump));
                }
            }
        }
    }
    best.map_or(clumps(x, y)[0], |(_, clump)| clump)
}
