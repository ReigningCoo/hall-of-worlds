//! Options a draft's writer shows beyond its fixed dropdowns (tailoring plan
//! PR 3b-3): each kind's own, as many as it has (up to `MOST_EXTRA`), each
//! with its tool's word, the values it can take given the others and the
//! one asked: garments' (`garment_options.rs`), and those a craft's table
//! gives a tool to (`field_options.rs`).

use shared::clothing::GarmentOpt;
use shared::item_form::{Field, RollRequest};

use super::garment_options;
use super::option_asking::asking;
use super::option_value::OptionValue;

/// How many extra dropdowns a writer has.
pub const MOST_EXTRA: usize = 8;

/// Which option an extra dropdown asks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExtraKey {
    /// A garment's own option (`shared::clothing::GarmentOpt`).
    Garment(GarmentOpt),
    /// An option of its form (`field_options.rs`).
    Field(Field),
}

/// A value an extra dropdown offers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExtraValue {
    /// A garment option's, by its place in the garment's own table.
    Garment(u8),
    Field(OptionValue),
}

/// One extra dropdown's option.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExtraOption {
    pub key: ExtraKey,
    /// What it says when nothing is asked ("Any length (Shears)").
    pub any: String,
    /// Each value and its words.
    pub values: Vec<(ExtraValue, String)>,
    /// The value asked, if any.
    pub chosen: Option<ExtraValue>,
}

/// `request` asking `value` of `key` (none: rolled again).
pub fn extra_asking(request: RollRequest, key: ExtraKey, value: Option<ExtraValue>) -> RollRequest {
    match (key, value) {
        (ExtraKey::Garment(opt), Some(ExtraValue::Garment(at))) => {
            garment_options::asking(request, opt, Some(at))
        }
        (ExtraKey::Garment(opt), _) => garment_options::asking(request, opt, None),
        (ExtraKey::Field(_), Some(ExtraValue::Field(value))) => asking(request, value),
        (ExtraKey::Field(field), _) => request.without(field),
    }
}
