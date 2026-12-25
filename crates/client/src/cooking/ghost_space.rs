//! What a cooking ghost (`ghosts`) is drawn as, by `craft_panel::ghost_shown`:
//! the kind's usual item, faint, with how many are missing (liquids in
//! 100 ml, meat in 100 g), its tip naming the foods; and a row's missing intermediate,
//! its source space framed red. Each tip says what is wanted.

use shared::cooking::RecipeInput;
use shared::item::Inventory;
use shared::item_text::KindToken;

use super::bench::{Bench, Kind};
use super::reading::{Naming, foods_named, input_token};
use super::spaces::{ML_STEP, Place, SpaceIcons, shown_count};
use crate::craft_panel;
use crate::dom::SlotShown;

/// The step's `n`th ghost's look and tip, if it has one
/// (`craft_panel::ghost_shown`).
pub(super) fn ghost_shown(
    (bench, carried): (&Bench, &Inventory),
    (step, n): (usize, usize),
    aimed: Option<bool>,
    (icons, naming): (&SpaceIcons, Naming),
) -> Option<(SlotShown, String)> {
    let station = bench.steps.get(step)?;
    let ghost = station.ghosts(carried).get(n).copied()?;
    let wanted = station.wanted.get(ghost.input)?;
    let item = input_token(wanted).as_ref().and_then(KindToken::stand_in);
    let (count, words) = match wanted {
        RecipeInput::Food { foods, .. } => (
            ghost.missing,
            format!("{} × {}", ghost.missing, foods_named(foods, naming)),
        ),
        RecipeInput::Liquid { foods, .. } => (
            ghost.missing.div_ceil(ML_STEP),
            format!("{} ml of {}", ghost.missing, foods_named(foods, naming)),
        ),
        RecipeInput::Weighed { foods, .. } => (
            shown_count(Kind::Weighed, ghost.missing),
            format!("{} g of {}", ghost.missing, foods_named(foods, naming)),
        ),
        RecipeInput::Water { .. } => (
            ghost.missing.div_ceil(ML_STEP),
            format!("{} ml of water", ghost.missing),
        ),
    };
    let icon = icons.of(Place::Ghost(step, n));
    let shown = craft_panel::ghost_shown(
        (item.as_ref(), count),
        icon,
        aimed,
        (&words, "cook without it"),
    );
    Some(shown)
}

/// A row's source space while the intermediate a recipe wants is missing.
pub(super) fn source_missing_tip(bench: &Bench, row: u8) -> Option<String> {
    let rest = bench.source_missing(usize::from(row))?;
    Some(format!(
        "Missing your {}, to start the row from",
        rest.name().to_lowercase()
    ))
}
