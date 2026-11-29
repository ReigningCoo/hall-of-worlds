//! Each part's name in the colour of the quality this player would take it
//! at (`common::quality_colour`), or red when beyond them. Markup has no
//! colours of its own, so the words built in each row's name are coloured
//! here, every frame the panel is open (only changes are written).

use bevy::prelude::*;
use shared::butchery::Taking;

use super::panel::ButcherPanel;
use crate::common::quality_colour;
use crate::widgets::UiId;

/// A part beyond the player's skill.
const BEYOND: Color = Color::srgb(0.95, 0.25, 0.2);

/// The colour a part's name is shown in.
pub(super) fn colour_of(taking: Taking) -> Color {
    match taking {
        Taking::At(quality) => quality_colour(quality),
        Taking::Beyond => BEYOND,
    }
}

/// Colours the words in every row's name.
pub(super) fn colour_rows(
    panel: Res<ButcherPanel>,
    names: Query<(Entity, &UiId)>,
    children: Query<&Children>,
    mut words: Query<&mut TextColor>,
) {
    let Some(shown) = panel.0.as_ref().and_then(|open| open.shown.as_ref()) else {
        return;
    };
    for (entity, id) in &names {
        if id.parts() != ("butcher", "name") {
            continue;
        }
        let Some(part) = id.index().and_then(|at| shown.get(at)) else {
            continue;
        };
        let colour = TextColor(colour_of(part.taking));
        let within = std::iter::once(entity).chain(children.iter_descendants(entity));
        for one in within {
            if let Ok(mut words) = words.get_mut(one) {
                words.set_if_neq(colour);
            }
        }
    }
}
