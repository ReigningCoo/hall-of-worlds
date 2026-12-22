//! Where a skin is from inside it: what is laid on it (tack, eyes, a mane) is put where
//! a line out of the body leaves it.

use bevy::prelude::*;

use super::Skin;

impl Skin {
    /// How far from a point inside this way it ends, looking no further than `most`.
    pub(in crate::item_art::body) fn leaves(&self, from: Vec3, way: Vec3, most: f32) -> f32 {
        let outside = |far: f32| self.outside(from + way * far);
        let least = most * 0.004;
        let (mut inside, mut far) = (0.0, 0.0);
        // Out by how deep it is, which may be too far: then back between the two.
        loop {
            let out = outside(far);
            if out >= 0.0 {
                break;
            }
            if far > most {
                return far;
            }
            inside = far;
            far += (-out).max(least);
        }
        for _ in 0..5 {
            let middle = (inside + far) / 2.0;
            match outside(middle) < 0.0 {
                true => inside = middle,
                false => far = middle,
            }
        }
        far
    }
}
