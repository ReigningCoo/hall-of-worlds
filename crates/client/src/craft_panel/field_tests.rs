//! What the draft writers' extra dropdowns offer (`field_options.rs`), for
//! each craft's book to prove it can make (`options_tests.rs` of Smithing's
//! Patterns, Leatherwork's Templates and Woodwork's Plans).

use shared::craft::Draft;
use shared::item::ItemKind;
use shared::item_form::{Field, RollRequest};

use super::draft_writer::DraftWriter;
use super::extra_options::{ExtraKey, ExtraOption, MOST_EXTRA, extra_asking};
use super::field_options::{drop_unoffered, options};
use super::letting_go::{kept_to, let_go};
use super::option_asking::asking;
use super::option_value::{asked, values};

/// The extra dropdowns `writer` shows for `kind`, letting go of what it must.
pub fn shown(writer: &DraftWriter, kind: ItemKind, request: &mut RollRequest) -> Vec<ExtraOption> {
    let table = writer.table.as_ref();
    drop_unoffered(kind, request, table);
    let found = let_go(kind, request, &writer.only);
    let options = options(kind, request, table, &found, &writer.only);
    assert!(options.len() <= MOST_EXTRA, "{kind:?} has too many");
    options
}

/// Every draft of one extra option chosen, in every construction offered.
pub fn drafts(writer: &DraftWriter, kinds: &[ItemKind]) -> Vec<(Draft, Field)> {
    let mut drafts = Vec::new();
    for &kind in kinds {
        let mut bare = RollRequest::NONE;
        let found = let_go(kind, &mut bare, &writer.only);
        let made = kept_to(values(Field::Construction, &found), &writer.only);
        let starts = made.into_iter().map(|made| asking(bare, made));
        for mut start in std::iter::once(bare).chain(starts) {
            for option in shown(writer, kind, &mut start) {
                let ExtraKey::Field(field) = option.key else {
                    panic!("only a craft's own options");
                };
                for (value, words) in option.values {
                    let mut request = extra_asking(start, option.key, Some(value));
                    assert!(asked(&request, field).is_some(), "{kind:?}: {words}");
                    let chosen = request;
                    shown(writer, kind, &mut request);
                    assert_eq!(request, chosen, "{kind:?} lets go of {words}");
                    drafts.push((Draft::new(kind, None, request), field));
                }
            }
        }
    }
    drafts
}

/// Checks every one of `wanted` is an option of some draft.
pub fn all_offered(drafts: &[(Draft, Field)], wanted: &[Field]) {
    for field in wanted {
        let offered = drafts.iter().any(|(_, offered)| offered == field);
        assert!(offered, "{field:?} is never offered");
    }
}

/// Checks a craft's rules `kept` what `draft` asks of `field`.
pub fn keeps(draft: &Draft, field: Field, kept: &RollRequest) {
    let wanted = asked(&draft.request, field);
    assert_eq!(asked(kept, field), wanted, "{draft:?}");
}
