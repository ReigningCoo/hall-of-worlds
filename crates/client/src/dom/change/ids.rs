//! Which entities have each id, as written, so that a change finds its
//! element at once however many ids there are (a list of a few hundred rows is
//! filled with a change or more a row). Kept by observers as ids come and go,
//! so it is right even between one change and the next.

use std::collections::HashMap;

use bevy::prelude::*;

use crate::dom::parts::{ControlOf, Element};
use crate::widgets::UiId;

/// Every entity with an id, by the id as written (`form/name.2`). Usually
/// one each; a document replaced in the frame may have two for a moment.
#[derive(Resource, Default)]
pub(in crate::dom) struct KnownIds(HashMap<String, Vec<Entity>>);

/// Keeps `KnownIds` from now on.
pub(in crate::dom) fn add(app: &mut App) {
    app.init_resource::<KnownIds>()
        .add_observer(learn_id)
        .add_observer(forget_id);
}

fn learn_id(given: On<Insert<UiId>>, ids: Query<&UiId>, mut known: ResMut<KnownIds>) {
    if let Ok(id) = ids.get(given.entity) {
        known
            .0
            .entry(id.to_string())
            .or_default()
            .push(given.entity);
    }
}

/// Before an id is taken off, replaced or goes with its entity.
fn forget_id(taken: On<Discard<UiId>>, ids: Query<&UiId>, mut known: ResMut<KnownIds>) {
    let Ok(id) = ids.get(taken.entity) else {
        return;
    };
    let written = id.to_string();
    let Some(entities) = known.0.get_mut(&written) else {
        return;
    };
    entities.retain(|&entity| entity != taken.entity);
    if entities.is_empty() {
        known.0.remove(&written);
    }
}

/// The element with this id, as written: the newest, if there are two.
pub(super) fn find(world: &World, id: &str) -> Option<Entity> {
    let entities = world.resource::<KnownIds>().0.get(id)?;
    entities.iter().rev().find_map(|&entity| {
        // A control's id is on its widget: the element is what holds that.
        match world.get::<ControlOf>(entity) {
            Some(&ControlOf(element)) => Some(element),
            None => world.get::<Element>(entity).map(|_| entity),
        }
    })
}

#[cfg(test)]
mod tests;
