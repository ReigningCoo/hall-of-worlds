//! Panniers: a pad over the back, a large basket hanging either side from two straps
//! over it, and a girth beneath.

use bevy::prelude::*;
use shared::body::Layout;

use super::fit::Fit;
use super::place::on_back;
use super::sheet::{Sheet, rows};
use super::strap::Round;
use super::{Hold, Parts, Stuff, basket};

/// Where they go on a plain back.
const USUAL: [f32; 2] = [0.36, 0.7];

/// A basket's half length, as a share of the trunk's; how high its mouth is over the
/// trunk's middle and how low its foot, as shares of the trunk's half depth; and its
/// half width, as a share of the trunk's.
const LONG: f32 = 0.17;
const MOUTH: f32 = 0.5;
const FOOT: f32 = 0.95;
const WIDE: f32 = 0.34;
/// How near the ground a foot may be, as a share of how high the trunk's middle is.
const LOW: f32 = 0.2;

pub(super) fn build(parts: &mut Parts, fit: &Fit, layout: &Layout) {
    let place = on_back(layout, USUAL);
    let share = place.middle();
    let (middle, trunk) = (fit.middle(share), fit.half(share));
    let thick = fit.long * 0.014;
    let pad = Sheet {
        rows: &rows::<8>([place.from, place.to]),
        down: 0.95,
        thick,
        over: 0.0,
        open: place.hump,
    };
    pad.build(parts.of(Stuff::Cloth, Hold::Trunk), fit);

    let half = Vec3::new(
        trunk.x * WIDE,
        trunk.y * (MOUTH + FOOT) / 2.0,
        fit.long * LONG,
    );
    let top = middle.y + trunk.y * MOUTH;
    let foot = (top - half.y * 2.0).max(middle.y * LOW);
    let half = half.with_y((top - foot) / 2.0);
    // Beside the widest of the body there, the tops of its legs too.
    let beside = fit.beside([foot, top], [middle.z - half.z, middle.z + half.z]);
    let out = beside + thick * 0.4 + half.x;
    for side in [-1.0, 1.0] {
        basket(parts, Vec3::new(side * out, top, middle.z), half);
    }

    // The straps they hang from, over the pad.
    let leather = parts.of(Stuff::Leather, Hold::Trunk);
    let apart = match place.hump {
        Some([from, to]) => [(place.from + from) / 2.0, (place.to + to) / 2.0],
        None => [share - LONG * 0.5, share + LONG * 0.5],
    };
    for at in apart {
        let strap = Sheet {
            rows: &rows::<2>([at - 0.014, at + 0.014]),
            down: 0.85,
            thick: thick * 0.7,
            over: thick,
            open: None,
        };
        strap.build(leather, fit);
    }
    Round::trunk(fit, share).strap(leather, fit, [fit.long * 0.045, thick * 0.6], 0.2);
}
