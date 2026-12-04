//! Which of Glassblowing's tools decides which option of what it makes
//! (`craft::OptionTable`): the Blowing Iron a vessel's kind, as the gather
//! is blown to its size. Its material is always the glass's (`craft::
//! finish`); what it holds is never kept, so it is made empty. Size, shape,
//! rims, handles and feet are no options yet: the Jacks and Pontil decide
//! none.

use super::Tool;
use crate::craft::{Decides, Draft, OptionTable};
use crate::item::ItemKind;
use crate::item_form::{Field, RollRequest};

/// The Blowing Iron decides a vessel's kind.
pub const OPTIONS: OptionTable = OptionTable(&[Decides {
    tool: ItemKind::BlowingIron,
    field: Field::Vessel,
    kinds: &[ItemKind::Vessel],
}]);

/// The request a product is finished from: the draft's, cut down to the
/// options the tools `used` decided (so never a liquid or a potion).
pub fn request_for(draft: &Draft, used: &[Tool]) -> RollRequest {
    let used: Vec<ItemKind> = used.iter().filter_map(|tool| tool.item()).collect();
    OPTIONS.kept(draft.kind, draft.request, &used)
}
