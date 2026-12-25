//! Each row's item in its slot, and each row on a background coloured by how well its item works now
//! (owner: effectiveness, `1 − (1 − c)²`, not the raw condition), red to
//! green (`common::condition_colour`), washed so its words stay readable.
//! Markup has no colours of its own, so the rows' strips are coloured
//! here, every frame the panel is open (only changes are written).

use bevy::prelude::*;

use super::panel::RepairPanel;
use crate::common::condition_colour;
use crate::dom::{SlotShown, SlotThing};
use crate::widgets::{ItemName, UiId};

/// How much of the colour shows over the parchment.
const WASH: f32 = 0.45;

/// The colour behind a row whose item works at `effectiveness`.
pub(super) fn row_colour(effectiveness: u16) -> Color {
    condition_colour(effectiveness).with_alpha(WASH)
}

/// Every slot, with its id and what it is named for.
type Slots<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static UiId,
        &'static mut SlotShown,
        Option<&'static ItemName>,
    ),
>;

/// Puts each row's item in its slot, shrunk to one place whatever its
/// shape, named for its popup: when the rows change, and once their slots are
/// there.
pub(super) fn fill_slots(
    panel: Res<RepairPanel>,
    mut slots: ParamSet<(Query<(), Added<SlotShown>>, Slots)>,
    mut commands: Commands,
) {
    let new = !slots.p0().is_empty();
    if panel.document.is_none() || !(panel.is_changed() || new) {
        return;
    }
    for (entity, id, mut slot, named) in &mut slots.p1() {
        if id.parts() != ("repair", "picture") {
            continue;
        }
        let Some(row) = id.index().and_then(|at| panel.rows.get(at)) else {
            continue;
        };
        let shown = SlotShown {
            thing: Some(SlotThing {
                item: row.item.clone(),
                count: 1,
                faded: false,
                pressable: false,
            }),
            ..SlotShown::default()
        };
        slot.set_if_neq(shown);
        // Named, so resting the pointer or a finger on it opens its popup.
        if named.is_none_or(|ItemName(item)| *item != row.item) {
            commands.entity(entity).insert(ItemName(row.item.clone()));
        }
    }
}

/// Colours every row's strip.
pub(super) fn colour_rows(
    panel: Res<RepairPanel>,
    mut rows: Query<(Entity, &UiId, Option<&mut BackgroundColor>)>,
    mut commands: Commands,
) {
    if panel.document.is_none() {
        return;
    }
    for (entity, id, background) in &mut rows {
        if id.parts() != ("repair", "row") {
            continue;
        }
        let Some(row) = id.index().and_then(|at| panel.rows.get(at)) else {
            continue;
        };
        let colour = BackgroundColor(row_colour(row.condition.effectiveness()));
        match background {
            Some(mut background) => {
                background.set_if_neq(colour);
            }
            None => {
                commands.entity(entity).insert(colour);
            }
        }
    }
}
