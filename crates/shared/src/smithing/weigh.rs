//! What a smithed item weighs of its metal, worked out alike when its blank
//! is shaped and when it is finished: only the options its tools decide, the
//! rest rolled from the same seed, sized for the same wearer. So a blank
//! finished as it was shaped for is always enough, and one shaped for
//! something lighter is not.

use super::{Blank, Step, blank_grams, product_grams, request_for, step_tools, used_tools};
use crate::craft::{Draft, finish_seed};
use crate::creature::CreatureKind;
use crate::id::Id;
use crate::item::Item;
use crate::material::Material;

/// What `draft` will weigh finished by all its blank's tools, once shaped of
/// `metal` by `shaping`, rolled from `rolls`; `None` for a draft its metal
/// can't keep to.
pub fn grams_to_shape(
    draft: &Draft,
    (blank, shaping): (Blank, &[Step]),
    metal: Material,
    rolls: Id,
    wearer: CreatureKind,
) -> Option<u32> {
    let route = blank.route();
    let steps = [shaping, route.finish, route.finish_may].concat();
    let request = request_for(draft, &step_tools(&steps));
    let draft = Draft { request, ..*draft };
    product_grams(&draft, metal, finish_seed(rolls), wearer)
}

/// `draft` as finishing `piece` with `steps` makes it: the options the tools
/// used on it decided, armour's construction its blank's.
pub fn finishing_draft(piece: &Item, draft: &Draft, steps: &[Step]) -> Option<Draft> {
    let work = piece.work()?;
    let mut draft = *draft;
    draft.request.construction = work.construction.or(draft.request.construction);
    let request = request_for(&draft, &used_tools(&work.history, steps));
    Some(Draft { request, ..draft })
}

/// Whether the `blank` in `piece` holds the metal for what `steps` finish it
/// into; `None` for what its metal can't keep to.
pub fn holds_enough(
    (blank, piece): (Blank, &Item),
    draft: &Draft,
    steps: &[Step],
    wearer: CreatureKind,
) -> Option<bool> {
    let work = piece.work()?;
    let draft = finishing_draft(piece, draft, steps)?;
    let seed = finish_seed(piece.rolls_from());
    let grams = product_grams(&draft, work.material, seed, wearer)?;
    Some(blank_grams(blank, grams) <= work.grams)
}
