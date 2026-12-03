//! The weapon in a holder hung at the hip (leatherwork plan PR 2), built as
//! it is held (`held::held_of`), in the holder's own frame (throat at 0, up
//! along +y): a sheath's or scabbard's point down with only the hilt out of
//! the throat, a frog's head up with the haft through its loop.

use bevy::prelude::*;
use shared::sheath::Hanger;

use super::super::Look;
use super::super::armour::set::Coloured;
use super::super::held::held_of;

/// How far into a sheath a piece may reach and still be drawn, in mm: the
/// hilt's foot, never the blade.
const SHOWN_BELOW_THROAT: f32 = 15.0;

/// How far above the belt a weapon hung in a frog reaches, in mm.
const FROG_TOP: f32 = 40.0;

/// The weapon in a holder of this kind, in the holder's frame, unmoved: the
/// caller turns and places it as it does the holder.
pub(super) fn sheathed_pieces(weapon: &Look, hanger: Hanger) -> Coloured {
    let Some(held) = held_of(weapon) else {
        return Coloured::new();
    };
    match hanger {
        Hanger::Frog => {
            // Upright as held, its top a little over the belt.
            let corners = held
                .pieces
                .iter()
                .flat_map(|(triangles, _)| triangles.iter().flatten());
            let top = corners.map(|point| point.y).fold(f32::MIN, f32::max);
            let lift = Vec3::Y * (FROG_TOP - top);
            (held.pieces.into_iter())
                .map(|(triangles, material)| {
                    let moved = triangles.into_iter().map(|t| t.map(|p| p + lift));
                    (moved.collect(), material)
                })
                .collect()
        }
        // Turned point down about the guard (at 0 along a blade), half a turn
        // so nothing is mirrored, and only what is out of the throat kept.
        Hanger::Sheath | Hanger::Scabbard => (held.pieces.into_iter())
            .map(|(triangles, material)| {
                let turned = triangles
                    .into_iter()
                    .map(|t| t.map(|p| Vec3::new(-p.x, -p.y, p.z)))
                    .filter(|t| t.iter().all(|p| p.y >= -SHOWN_BELOW_THROAT));
                (turned.collect(), material)
            })
            .filter(|(triangles, _): &(Vec<_>, _)| !triangles.is_empty())
            .collect(),
    }
}
