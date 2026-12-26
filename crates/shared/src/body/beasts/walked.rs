//! Forelegs that are leather wings (`Wings::Walked`, dragons plan): a wyvern's, walked on
//! folded, as a bat's or a pterosaur's. The arm goes out and back to a high elbow, the
//! long forearm forwards and down to the wrist, and a short hand stands on the ground. The
//! long fingers of the wing go back from the wrist (`item_art`'s `wings`).

use super::super::Side;
use super::super::layout::{Bone, Girdle, Limb, MAX_BONES, Role};

/// How long each bone is, in thousandths of the height of the shoulder, and which way it
/// goes (out, up and forwards, of a thousand); the hand takes the rest of the way down.
const ARM: (i32, [i32; 3]) = (490, [550, -120, -820]);
const FOREARM: (i32, [i32; 3]) = (970, [90, -810, 575]);
/// How far forwards the hand stands, in thousandths of how far down it goes.
const HAND: i32 = 300;

/// A wing from a shoulder this high and this far `apart`, its thickness at the top and at
/// each joint, on a hand this long.
pub(super) fn walked(side: Side, apart: i32, height: i32, radii: [i32; 4], hand: i32) -> Limb {
    let mut bones = [None; MAX_BONES];
    let mut left = height;
    for (at, (long, way)) in [ARM, FOREARM].into_iter().enumerate() {
        let span = height * long / 1000;
        left += span * way[1] / 1000;
        bones[at] = Some(Bone {
            span,
            way,
            radius: radii[at],
            end_radius: radii[at + 1],
        });
    }
    bones[2] = Some(Bone {
        span: left,
        way: [0, -1000, HAND],
        radius: radii[2],
        end_radius: radii[3],
    });
    Limb {
        role: Role::Foreleg,
        girdle: Girdle::Shoulders,
        side,
        apart,
        bones,
        foot: hand,
    }
}
