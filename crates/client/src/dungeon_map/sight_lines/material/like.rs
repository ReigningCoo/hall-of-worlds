//! Whether another floor's surface is drawn as the scene's own is
//! (`other_floors::look`).

use super::SightMask;

impl SightMask {
    /// Whether this is drawn as `scene` is, but neither cut by the edge of
    /// sight nor lit by radiance. The wedge and the mask's place may differ:
    /// others keep those.
    pub fn uncut_like(&self, scene: &SightMask) -> bool {
        let (own, like) = (&self.params, &scene.params);
        own.side == 0.0
            && own.radiance == 0.0
            && own.sepia == like.sepia
            && own.plain == like.plain
            && own.repeat == like.repeat
            && own.relief == like.relief
            && own.levels == like.levels
            && own.flowing == like.flowing
            && own.liquid == like.liquid
            && own.ground_origin == like.ground_origin
            && own.ground_size == like.ground_size
            && own.ground_repeat == like.ground_repeat
            && self.relief == scene.relief
            && self.ground_layers == scene.ground_layers
            && self.ground_map == scene.ground_map
    }
}
