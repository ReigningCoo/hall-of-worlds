//! An animal's skin as one surface: its trunk, neck, head, upper legs and the muscles
//! over them described as simple solids (`solid.rs`, `ringed.rs`, `muscles.rs`),
//! blended where they meet (`blend.rs`) and turned into triangles (`surface.rs`), so
//! no leg or neck is a tube stuck into another. Only four-legged animals' bodies, and
//! a taur's lower one. What is thin (shanks, feet, ears, horns, a tail) is still drawn
//! round its own path, from inside the skin.

use shared::body::{Layout, Role};

use super::Shaped;

mod blend;
mod grid;
mod muscles;
mod ringed;
mod solid;
mod surface;

use blend::Blend;
pub(in crate::item_art) use ringed::Ringed as TrunkSolid;

/// Whether a body is drawn as one skin: level on forelegs and hind legs under it, not
/// sprawling out at its sides as a reptile's, with a measured head or none.
pub(super) fn is_animal(layout: &Layout) -> bool {
    layout.spine.pitch >= 45
        && !layout.parts.sprawl
        && (layout.head.shape.is_some() || layout.head.length <= 0)
        && layout.limbs().any(|limb| limb.role == Role::Foreleg)
}

/// The skin of an animal's trunk, neck, head and upper legs.
pub(super) fn build(layout: &Layout) -> Shaped {
    surface::build(&solids(layout))
}

/// An animal's trunk alone, for telling how far a point is outside it.
pub(in crate::item_art) fn trunk_solid(layout: &Layout) -> Option<TrunkSolid> {
    is_animal(layout).then(|| ringed::trunk_solid(layout))
}

/// What it is blended from.
fn solids(layout: &Layout) -> Blend {
    let mut blend = Blend::default();
    ringed::trunk(&mut blend, layout);
    ringed::neck_and_head(&mut blend, layout);
    muscles::build(&mut blend, layout);
    blend
}

#[cfg(test)]
mod tests;
