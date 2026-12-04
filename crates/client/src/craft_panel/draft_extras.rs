//! A draft writer's extra dropdowns (`draft_extra_0` to `_7`, tailoring
//! plan PR 3b-3): shown for the options `extra_options` finds for the kind,
//! the rest hidden; a choice asks its value (`extra_asking`).

use shared::item::ItemKind;
use shared::item_form::RollRequest;

use super::extra_options::{ExtraOption, MOST_EXTRA, extra_asking, extra_options};
use crate::dom::Dom;

/// An extra dropdown's id in `form`.
fn extra_id(form: &str, at: usize) -> String {
    format!("{form}/draft_extra_{at}")
}

/// Shows the extra dropdowns for `kind`, letting go of asked values no
/// longer possible in `request`; `shown` is what they were last given and
/// becomes what they are now.
pub(super) fn show_extras(
    dom: &mut Dom,
    form: &str,
    kind: Option<ItemKind>,
    request: &mut RollRequest,
    shown: &mut Vec<ExtraOption>,
) {
    let now = kind.map_or_else(Vec::new, |kind| extra_options(kind, request));
    for at in 0..MOST_EXTRA {
        let id = extra_id(form, at);
        let option = now.get(at);
        dom.set_flag(&id, "hidden", option.is_none());
        let Some(option) = option else { continue };
        let was = shown.get(at);
        if was.is_none_or(|was| was.any != option.any || was.values != option.values) {
            let names = option.values.iter().map(|(_, name)| name.clone());
            let all = std::iter::once(option.any.clone()).chain(names);
            dom.set_options(&id, all.enumerate().map(|(at, n)| (at.to_string(), n)));
        }
        let selected = (option.chosen)
            .and_then(|chosen| option.values.iter().position(|&(at, _)| at == chosen))
            .map_or(0, |at| at + 1);
        dom.set(&id, "value", &selected.to_string());
    }
    *shown = now;
}

/// The request after choosing entry `index` (0 for "Any ...") of the extra
/// dropdown named `name`, if it is one.
pub(super) fn extra_press(
    name: &str,
    index: usize,
    shown: &[ExtraOption],
    request: RollRequest,
) -> Option<RollRequest> {
    let at: usize = name.strip_prefix("draft_extra_")?.parse().ok()?;
    let option = shown.get(at)?;
    let value = index
        .checked_sub(1)
        .and_then(|at| option.values.get(at))
        .map(|&(v, _)| v);
    Some(extra_asking(request, option.key, value))
}
