//! Shading surfaces smooth: which way is out at each corner, shared by the faces that
//! meet there but for those across a sharp edge.

use bevy::platform::collections::HashMap;
use bevy::prelude::*;

use super::Triangle;
use super::shaped::facing;

/// Faces meeting at less than this (its cosine: about 60°) are shaded as one surface.
const CREASE: f32 = 0.5;

/// The ways out of these pieces' corners, shaded as one surface wherever they share
/// corners. Corners are one where they are the same to `1 / weld`.
pub(in crate::item_art) fn smooth_normals<const N: usize>(
    pieces: [&[Triangle]; N],
    weld: f32,
) -> [Vec<Triangle>; N] {
    let mut each = smooth_all(&pieces, weld).into_iter();
    std::array::from_fn(|_| each.next().unwrap_or_default())
}

/// The same of any number of pieces.
pub(in crate::item_art) fn smooth_all(pieces: &[&[Triangle]], weld: f32) -> Vec<Vec<Triangle>> {
    let faces = || pieces.iter().copied().flatten();
    // Each corner's place, numbered.
    let mut places: HashMap<[i32; 3], usize> = HashMap::default();
    let numbers: Vec<[usize; 3]> = faces()
        .map(|face| {
            face.map(|corner| {
                let key = (corner * weld).round().as_ivec3().to_array();
                let next = places.len();
                *places.entry(key).or_insert(next)
            })
        })
        .collect();
    // The faces meeting at each place, one place after another: each its way out and
    // size together, so bigger faces count for more.
    let mut starts = vec![0; places.len() + 1];
    for &place in numbers.iter().flatten() {
        starts[place + 1] += 1;
    }
    for at in 1..starts.len() {
        starts[at] += starts[at - 1];
    }
    let mut filled = starts.clone();
    let mut meeting = vec![Vec3::ZERO; numbers.len() * 3];
    for (face, places) in faces().zip(&numbers) {
        let facing = facing(face);
        for &place in places {
            meeting[filled[place]] = facing;
            filled[place] += 1;
        }
    }
    let mut numbers = numbers.iter();
    (pieces.iter())
        .map(|piece| {
            (piece.iter().zip(numbers.by_ref()))
                .map(|(face, places)| {
                    let own = facing(face).normalize_or(Vec3::Z);
                    places.map(|place| {
                        (meeting[starts[place]..starts[place + 1]].iter())
                            .filter(|other| other.dot(own) >= other.length() * CREASE)
                            .sum::<Vec3>()
                            .normalize_or(own)
                    })
                })
                .collect()
        })
        .collect()
}
