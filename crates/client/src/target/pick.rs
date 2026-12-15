//! Targeting by pointing: the menu of choices opening (`common::FabOpened`:
//! a right click, a right press held, or a finger held still) on a creature
//! targets it at once, so Attack and spells go at it; on nothing at all, it
//! clears the target.

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use shared::id::Id;

use super::choose::{Pointing, pointing};
use crate::common::{FabOpened, HoveredBag, HoveredInSky, HoveredOnMap, Other, Target};
use crate::view3d::HoveredToken;

/// What is under the pointer, as far as targeting goes.
#[derive(SystemParam)]
pub(super) struct UnderPointer<'w, 's> {
    hovered: Res<'w, HoveredToken>,
    others: Query<'w, 's, &'static Other>,
    bag: Res<'w, HoveredBag>,
    place: Res<'w, HoveredOnMap>,
    sky: Res<'w, HoveredInSky>,
}

impl UnderPointer<'_, '_> {
    /// The creature under the pointer, if any.
    fn creature(&self) -> Option<Id> {
        let token = self.hovered.0?;
        self.others.get(token).ok().map(|other| other.id)
    }

    /// Whether anything else on the map that answers the pointer is under it.
    fn something(&self) -> bool {
        self.hovered.0.is_some()
            || self.bag.0.is_some()
            || self.place.0.is_some()
            || self.sky.0.is_some()
    }
}

/// The menu opening on a creature targets it, and on nothing clears the
/// target. (The menu only opens on the map, never on the interface.)
pub(super) fn pick_on_open(
    mut opened: MessageReader<FabOpened>,
    under: UnderPointer,
    mut target: ResMut<Target>,
) {
    if opened.read().last().is_none() {
        return;
    }
    match pointing(under.creature(), under.something()) {
        Pointing::Target(id) => {
            target.set_if_neq(Target(Some(id)));
        }
        Pointing::Clear => {
            target.set_if_neq(Target(None));
        }
        Pointing::Keep => {}
    }
}
