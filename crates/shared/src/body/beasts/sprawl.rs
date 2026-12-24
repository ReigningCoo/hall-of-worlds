//! Sprawled legs (Bestiary plan PR 9): a crocodile's, a lizard's or a
//! tortoise's, out at the sides of a low trunk. The upper bone reaches out
//! nearly level to the elbow or knee, the lower one comes down to the foot,
//! and the foot turns forwards on the ground, set wide. A tortoise's stand closer in,
//! under the edge of its shell.

use super::super::Side;
use super::super::layout::{Bone, Girdle, Limb, MAX_BONES, Role};

/// How far out the upper bone reaches, in hundredths of the height the leg
/// hangs from, and how much it drops on its way, in thousandths of that.
const OUT: [i32; 2] = [70, 250];
/// The same under a shell, dropping as far as the others.
const SHELLED: [i32; 2] = [38, 460];
/// How much of what is left the lower bone takes down to the ankle; the foot
/// takes the rest.
const DOWN: i32 = 80;

/// A sprawled leg from `height` above the ground, its radii at the top and at
/// each joint (`Fourfoot::fore`, `hind`), its upper bone leaning forwards (+)
/// or back (-) so many millimetres per metre.
pub(super) fn sprawled(
    (role, girdle, side): (Role, Girdle, Side),
    apart: i32,
    height: i32,
    radii: [i32; 4],
    forward: i32,
    foot: i32,
    shelled: bool,
) -> Limb {
    let [reach, slope] = if shelled { SHELLED } else { OUT };
    let out = height * reach / 100;
    let drop = out * slope / 1000;
    let down = (height - drop) * DOWN / 100;
    let ankle = height - drop - down;
    let mut bones = [None; MAX_BONES];
    // The way's downward part is a thousand per metre for the lower bones, so
    // their spans are how far each comes down.
    bones[0] = Some(Bone {
        span: out,
        way: [1000, -slope, forward],
        radius: radii[0],
        end_radius: radii[1],
    });
    bones[1] = Some(Bone {
        span: down,
        way: [150, -1000, -forward / 4],
        radius: radii[1],
        end_radius: radii[2],
    });
    bones[2] = Some(Bone {
        span: ankle,
        way: [0, -1000, 200],
        radius: radii[2],
        end_radius: radii[3],
    });
    Limb {
        role,
        girdle,
        side,
        apart,
        bones,
        foot,
    }
}
