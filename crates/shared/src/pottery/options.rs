//! Which of Pottery's tools decides which option of what it makes (owner:
//! options belong to tool steps). The Potter's Wheel's own wheel decides a
//! vessel's kind and the size, as it is thrown; it is no item, so it stands
//! outside `craft::OptionTable`, whose rows are items: `OPTIONS` has none,
//! and `request_for` keeps the wheel's. Its material is always the clay's
//! body (`craft::finish`); what it holds is never kept, so it is made empty.
//! Foot, handle, slip, sgraffito and glaze are no options yet: the Turning
//! Tool and Glaze Mop decide none (their looks come with the client, PR 5).

use crate::craft::{Draft, OptionTable};
use crate::item_form::{Field, RollRequest};
use crate::material::Material;

/// Pottery's table of carried tools' options: none yet.
pub const OPTIONS: OptionTable = OptionTable(&[]);

/// The options the wheel decides (with the draft's size): a vessel's kind.
pub const WHEEL_DECIDES: [Field; 1] = [Field::Vessel];

/// The request a product is finished from: the draft's, cut down to what
/// the wheel decided (every forming throws on it), in `body`.
pub fn request_for(draft: &Draft, body: Material) -> RollRequest {
    let mut request = (draft.request.asked().into_iter())
        .filter(|field| !WHEEL_DECIDES.contains(field))
        .fold(draft.request, |request, field| request.without(field));
    if crate::item_form::fields(draft.kind).contains(&Field::Material) {
        request.material = Some(body);
    }
    request
}
