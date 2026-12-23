//! A worn piece's parts by what they are made of, and what each covers.

use bevy::prelude::*;

use super::Stuff;
use crate::item_art::body::{Shaped, Triangle, smooth_all};

/// Corners are one if they are the same to this share of the whole piece (0.1 mm of a
/// robe), whatever size it is drawn at.
const FINEST: f32 = 16384.0;

/// What part of a worn piece covers, for how it bends on a creature's model
/// (`model`'s weights): the body, skirts and everything else never move with the
/// forearms or hands, so a hem by the hands stays put when they are raised; what is
/// on the arms (sleeves, cuffs, gloves, arm armour) moves with them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(in crate::item_art) enum Cover {
    #[default]
    Body,
    Arm,
}

/// Parts by what they are made of; the same stuff may come twice, once on the body
/// and once on the arms.
#[derive(Default)]
pub(in crate::item_art) struct Model {
    pub parts: Vec<(Stuff, Vec<Triangle>)>,
    /// What each of `parts` covers, in step with it.
    pub covers: Vec<Cover>,
    /// What parts added now cover.
    cover: Cover,
}

impl Model {
    pub(in crate::item_art) fn of(&mut self, stuff: Stuff) -> &mut Vec<Triangle> {
        let at = self.at(stuff, self.cover);
        &mut self.parts[at].1
    }

    /// The part of this stuff on the arms.
    pub(in crate::item_art) fn arm_of(&mut self, stuff: Stuff) -> &mut Vec<Triangle> {
        let at = self.at(stuff, Cover::Arm);
        &mut self.parts[at].1
    }

    fn at(&mut self, stuff: Stuff, cover: Cover) -> usize {
        let found = (self.parts.iter().zip(&self.covers))
            .position(|((have, _), covers)| *have == stuff && *covers == cover);
        found.unwrap_or_else(|| {
            self.parts.push((stuff, Vec::new()));
            self.covers.push(cover);
            self.parts.len() - 1
        })
    }

    /// Whatever `build` adds covers the arms.
    pub(in crate::item_art) fn on_arm(&mut self, build: impl FnOnce(&mut Model)) {
        let was = std::mem::replace(&mut self.cover, Cover::Arm);
        build(self);
        self.cover = was;
    }

    /// The same, every part on the arms: a piece worn only there.
    pub(in crate::item_art) fn all_on_arm(mut self) -> Self {
        let mut model = Model::default();
        model.on_arm(|model| {
            for (stuff, triangles) in std::mem::take(&mut self.parts) {
                model.of(stuff).extend(triangles);
            }
        });
        model
    }

    pub(in crate::item_art) fn join(&mut self, other: Model) {
        let was = self.cover;
        for ((stuff, triangles), cover) in other.parts.into_iter().zip(other.covers) {
            self.cover = cover;
            self.of(stuff).extend(triangles);
        }
        self.cover = was;
    }

    /// Each part with its stuff and what it covers, the `soft` ones shaded smooth, as
    /// one surface where they meet, the rest with every edge hard.
    pub(in crate::item_art) fn shaded(
        self,
        soft: impl Fn(Stuff) -> bool,
    ) -> Vec<(Stuff, Shaped, Cover)> {
        let (low, high) = self.bounds();
        let weld = FINEST / (high - low).max_element().max(f32::MIN_POSITIVE);
        let is_soft: Vec<bool> = self.parts.iter().map(|(stuff, _)| soft(*stuff)).collect();
        let softs: Vec<&[Triangle]> = (self.parts.iter().zip(&is_soft))
            .filter(|(_, soft)| **soft)
            .map(|((_, triangles), _)| triangles.as_slice())
            .collect();
        let mut normals = smooth_all(&softs, weld).into_iter();
        (self.parts.into_iter().zip(self.covers).zip(is_soft))
            .map(|(((stuff, triangles), cover), soft)| {
                let shaped = match soft.then(|| normals.next()).flatten() {
                    Some(normals) => Shaped::with_normals(triangles, normals),
                    None => Shaped::from(triangles),
                };
                (stuff, shaped, cover)
            })
            .collect()
    }

    pub(in crate::item_art) fn map(&mut self, change: impl Fn(Vec3) -> Vec3) {
        for (_, triangles) in &mut self.parts {
            for triangle in triangles.iter_mut() {
                *triangle = triangle.map(&change);
            }
        }
    }

    pub(in crate::item_art) fn bounds(&self) -> (Vec3, Vec3) {
        let corners = self.parts.iter().flat_map(|(_, t)| t.iter().flatten());
        corners.fold(
            (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN)),
            |(low, high), &corner| (low.min(corner), high.max(corner)),
        )
    }
}
