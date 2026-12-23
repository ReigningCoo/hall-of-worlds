//! A drawn token's root and the point its icon hangs from.

use bevy::prelude::*;

use super::assets::ring_radius;

/// The root of a drawn token, on the ground at its owner's place. It turns
/// only with the view's roll (the Hall's twist at the player, none
/// elsewhere), so its children stand upright in the view. `owner` is the
/// entity with the `Token`.
#[derive(Component)]
pub struct TokenView {
    pub owner: Entity,
    pub(in crate::view3d) anchor: Entity,
    /// Where a 3D model stands (`model`), in place of the icon.
    pub(in crate::view3d) model: Entity,
    /// The radius of the circle it stands on, in 3D units (`base_radius`),
    /// for clicks and what is laid round its feet.
    pub(in crate::view3d) radius: f32,
}

impl TokenView {
    /// The radius of the circle it stands on, in 3D units.
    pub fn radius(&self) -> f32 {
        self.radius
    }

    /// The radius of the target ring round it (`ring_radius`).
    pub fn ring_radius(&self) -> f32 {
        ring_radius(self.radius)
    }

    /// The entity its 3D model stands on (`ModelAnchor`), for placing things
    /// by the model's height.
    pub fn model_anchor(&self) -> Entity {
        self.model
    }
}

/// A point above each token that is turned to face the camera every frame.
/// The icon is its child: a flat quad in its XY plane, so it always shows the
/// same face to the camera, however the map is rotated. `shown` is the icon
/// path currently displayed; `scale` the owner's `TokenSize` scale.
#[derive(Component)]
pub struct IconAnchor {
    pub(super) shown: Option<String>,
    pub(super) scale: f32,
}

impl IconAnchor {
    /// How big the icon is drawn, relative to `TokenSize::Default`.
    pub fn scale(&self) -> f32 {
        self.scale
    }
}
