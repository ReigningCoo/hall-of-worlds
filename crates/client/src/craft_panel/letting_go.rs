//! Which of a draft's options are let go when its kind or another option
//! changes (`draft_writer.rs`): only those that no longer go with the rest,
//! one at a time, so one impossible value doesn't take the others with it.

use shared::item::{ItemKind, Quality};
use shared::item_form::{Choices, Field, RollRequest, choices, fields};

use super::option_value::{FIELDS, OptionValue, asked, values};

/// Lets go of what `request` asks that a `kind` can't be made with, given
/// the rest of it: what each option can be now.
///
/// An option that can still be something else goes before one with nothing
/// left to offer, as the fault lies with the first: each option's values are
/// found with the rest asked, so one impossible value empties every other's.
pub(super) fn let_go(kind: ItemKind, request: &mut RollRequest, only: &[OptionValue]) -> Choices {
    let mut found = choices(kind, Quality::Common, request);
    while let Some(field) = stale(kind, request, &found, only) {
        *request = request.without(field);
        found = choices(kind, Quality::Common, request);
    }
    found
}

/// The next option to let go of, if any asks what it can't be.
fn stale(
    kind: ItemKind,
    request: &RollRequest,
    found: &Choices,
    only: &[OptionValue],
) -> Option<Field> {
    let takes = fields(kind);
    let gone = FIELDS.into_iter().filter_map(|field| {
        let value = asked(request, field)?;
        let offered = match takes.contains(&field) {
            true => kept_to(values(field, found), only),
            false => Vec::new(),
        };
        (!offered.contains(&value)).then_some((field, offered.is_empty()))
    });
    // The first of the lowest: false (it could be something else) first.
    gone.min_by_key(|&(_, empty)| empty).map(|(field, _)| field)
}

/// `values` kept to those in `only` when any of them are there.
pub(super) fn kept_to(mut values: Vec<OptionValue>, only: &[OptionValue]) -> Vec<OptionValue> {
    if values.iter().any(|value| only.contains(value)) {
        values.retain(|value| only.contains(value));
    }
    values
}
