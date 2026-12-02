//! Where something let go on the clothes goes on: the Back row slings a
//! shield (shields plan PR 6).

use bevy::prelude::*;
use shared::creature::Location;
use shared::wear::WearAt;

use super::super::body::ClothesSlot;

/// Where something let go on the clothes over `front` goes on: on the back
/// on any slot of the Back row (a shield slung, shields plan PR 6), else as
/// usual.
pub(super) fn slot_at(
    front: Option<Entity>,
    parents: &Query<&ChildOf>,
    slots: &Query<&ClothesSlot>,
) -> WearAt {
    let up = front
        .into_iter()
        .flat_map(|front| std::iter::once(front).chain(parents.iter_ancestors(front)));
    let slot = up.filter_map(|entity| slots.get(entity).ok()).next();
    match slot {
        Some(ClothesSlot::Part(Location::Back, _)) => WearAt::Back,
        _ => WearAt::Usual,
    }
}
