//! Which of Tailoring's tools decides which option of what it makes
//! (`craft::OptionTable`; owner: options belong to tool steps). For now the
//! Shears decide padding's style and construction, the Vat its dye, the
//! Needle its finish; a garment's weave, pattern, lawn or net and colours
//! are its cloth's (the loom's and Vat's in a process before), and its
//! material always its cloth's (`craft::finish`). A garment's own cut,
//! closures, lining and trim follow in the next PR.

use super::{Product, Tool};
use crate::armour::Dye;
use crate::craft::{Decides, Draft, OptionTable};
use crate::item::ItemKind;
use crate::item_form::{Field, RollRequest, fields};

/// Every row: the first covering a kind and an option counts.
pub const OPTIONS: OptionTable = OptionTable(&[
    Decides {
        tool: ItemKind::Shears,
        field: Field::Style,
        kinds: &[],
    },
    Decides {
        tool: ItemKind::Shears,
        field: Field::Construction,
        kinds: &[],
    },
    Decides {
        tool: ItemKind::Vat,
        field: Field::Dye,
        kinds: &[],
    },
    Decides {
        tool: ItemKind::Needle,
        field: Field::Finish,
        kinds: &[],
    },
]);

/// The request a product is finished from: the draft's, cut down to the
/// options the tools `used` decided, padding's construction the
/// product's, and undyed (the colour is the cloth's or the Vat's, put on
/// after: `make`).
pub fn request_for(draft: &Draft, product: &Product, used: &[Tool]) -> RollRequest {
    let used: Vec<ItemKind> = used.iter().map(|tool| tool.item()).collect();
    let mut request = OPTIONS.kept(draft.kind, draft.request, &used);
    let takes = fields(draft.kind);
    if takes.contains(&Field::Construction) {
        request.construction = product.construction;
    }
    if takes.contains(&Field::Dye) {
        request.dye = Some(Dye::Natural);
    }
    request
}
