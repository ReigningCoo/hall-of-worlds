//! Other floors of a building (owner's design, 2026-11-16): the floors below,
//! each lowered by whole storeys and darker the further down, and the floors
//! above, raised, with a wedge towards the camera left out; drawn from what the
//! client has of them: what is seen of them now (`shared::floor_sight`), and
//! their remembered slices in sepia. See `docs/context/client/dungeon_map.md`.

mod above;
mod aim;
mod draw;
mod floors;
mod look;
mod one;
mod roof;
mod which;

use super::sight_lines::SurfaceMaterial;
pub(super) use above::{floor_above, own_stack};
pub(super) use aim::aim_wedge;
pub(super) use draw::draw_others;
pub(super) use floors::Floors;
pub(super) use look::follow_materials;
pub(super) use one::casting_place;
pub(super) use which::{floors_above as storeys_above, has_floors_below};
