//! Options a draft's writer shows as extra dropdowns from its craft's own
//! table (`craft::OptionTable`): a part's, a trap's or furniture's design,
//! footwear's shape, a torso's mail, scales and sleeves. Each names the
//! tool deciding it, as Tailoring's garments' do (`garment_options.rs`), and
//! is shown only where the craft has such a tool, so a dropdown is never one
//! that would do nothing.

use shared::craft::OptionTable;
use shared::item::ItemKind;
use shared::item_form::{Choices, Field, RollRequest, fields};

use super::extra_options::{ExtraKey, ExtraOption, ExtraValue};
use super::letting_go::kept_to;
use super::option_value::{OptionValue, any, asked, values, words};

/// The options shown here rather than in a dropdown of their own, in order.
const EXTRA_FIELDS: [Field; 16] = [
    Field::Trap,
    Field::Part,
    Field::Furniture,
    Field::FurnitureSize,
    Field::Build,
    Field::Height,
    Field::Toe,
    Field::Heel,
    Field::Fastening,
    Field::Decoration,
    Field::Links,
    Field::Weave,
    Field::Rings,
    Field::Sleeves,
    Field::ScaleShape,
    Field::PlateSize,
];

/// Whether `field` is one of these.
pub fn is_extra(field: Field) -> bool {
    EXTRA_FIELDS.contains(&field)
}

/// Whether a torso piece only has `field` in some constructions.
fn by_construction(field: Field) -> bool {
    use Field::{Links, PlateSize, Rings, ScaleShape, Sleeves, Weave};
    matches!(
        field,
        Links | Weave | Rings | Sleeves | ScaleShape | PlateSize
    )
}

/// Whether a craft with `table` offers `field` of `kind`, with `request` as
/// it stands. A torso's own parts wait for its construction, as that says
/// which it has and what it is made from. A trap's piece is no tool's: it is
/// what the draft is of.
fn offered(
    kind: ItemKind,
    request: &RollRequest,
    table: Option<&OptionTable>,
    field: Field,
) -> bool {
    let decided = table.is_some_and(|table| table.tool_for(kind, field).is_some());
    fields(kind).contains(&field)
        && (decided || field == Field::Trap)
        && (!by_construction(field) || request.construction.is_some())
}

/// Lets go of what `request` asks of options not offered now: call it before
/// finding what the others can be.
pub(super) fn drop_unoffered(
    kind: ItemKind,
    request: &mut RollRequest,
    table: Option<&OptionTable>,
) {
    for field in EXTRA_FIELDS {
        if !offered(kind, request, table, field) {
            *request = request.without(field);
        }
    }
}

/// The options of `kind` offered, each with its values in `found`, kept to
/// `only`; one with none is left out.
pub(super) fn options(
    kind: ItemKind,
    request: &RollRequest,
    table: Option<&OptionTable>,
    found: &Choices,
    only: &[OptionValue],
) -> Vec<ExtraOption> {
    (EXTRA_FIELDS.into_iter())
        .filter(|&field| offered(kind, request, table, field))
        .map(|field| {
            let tool = table.and_then(|table| table.tool_for(kind, field));
            ExtraOption {
                key: ExtraKey::Field(field),
                any: match tool {
                    Some(tool) => format!("{} ({})", any(field), tool_name(tool)),
                    None => any(field).to_owned(),
                },
                values: (kept_to(values(field, found), only).into_iter())
                    .map(|value| (ExtraValue::Field(value), words(value)))
                    .collect(),
                chosen: asked(request, field).map(ExtraValue::Field),
            }
        })
        .filter(|option| !option.values.is_empty())
        .collect()
}

/// A tool's name: Woodwork's mallet is a kind of hammer as an item, and no
/// other craft's hammer decides an option here.
fn tool_name(tool: ItemKind) -> &'static str {
    match tool {
        ItemKind::Hammer => "Mallet",
        tool => tool.def().name,
    }
}
