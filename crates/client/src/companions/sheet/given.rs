//! Something held let go of on the panel's name heading is given to the
//! companion, as on its entry down the left (companions' home plan PR 7,
//! `common::companions::TakesGiven`).

use bevy::prelude::*;

use super::state::SheetPanel;
use crate::common::companions::{OwnCompanions, TakesGiven};
use crate::widgets::UiId;

pub(super) fn mark_heading(
    new: Query<(Entity, &UiId), Added<UiId>>,
    panel: Res<SheetPanel>,
    owned: Res<OwnCompanions>,
    mut commands: Commands,
) {
    for (entity, id) in &new {
        if id.parts() != ("companion_sheet", "who") {
            continue;
        }
        let Some(one) = panel.0.as_ref().and_then(|open| owned.get(open.who)) else {
            continue;
        };
        commands.entity(entity).try_insert(TakesGiven {
            who: one.companion.id,
            kind: one.companion.kind,
            creature: one.look.kind,
        });
    }
}
