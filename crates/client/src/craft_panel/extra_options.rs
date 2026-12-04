//! Options a draft's writer shows beyond its fixed dropdowns (tailoring plan
//! PR 3b-3): each kind's own, as many as it has (up to `MOST_EXTRA`), each
//! with its tool's word, the values it can take given the others and the
//! one asked. Garments' (`garment_options.rs`) are the first; other crafts'
//! may add their own `ExtraKey`s.

use shared::clothing::GarmentOpt;
use shared::item::ItemKind;
use shared::item_form::RollRequest;

use super::garment_options;

/// How many extra dropdowns a writer has.
pub const MOST_EXTRA: usize = 8;

/// Which option an extra dropdown asks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExtraKey {
    /// A garment's own option (`shared::clothing::GarmentOpt`).
    Garment(GarmentOpt),
}

/// One extra dropdown's option.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExtraOption {
    pub key: ExtraKey,
    /// What it says when nothing is asked ("Any length (Shears)").
    pub any: String,
    /// Each value's place and words.
    pub values: Vec<(u8, String)>,
    /// The value asked, if any.
    pub chosen: Option<u8>,
}

/// The extra options `kind` takes with `request` as it stands, after
/// letting go of any asked value no longer possible.
pub fn extra_options(kind: ItemKind, request: &mut RollRequest) -> Vec<ExtraOption> {
    garment_options::options(kind, request)
}

/// `request` asking `value` of `key` (none: rolled again).
pub fn extra_asking(request: RollRequest, key: ExtraKey, value: Option<u8>) -> RollRequest {
    match key {
        ExtraKey::Garment(opt) => garment_options::asking(request, opt, value),
    }
}
