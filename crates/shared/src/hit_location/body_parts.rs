//! Every place on a body a blow can land, from its layout.

use super::head::{neck_and_head, tail};
use super::limbs::limbs;
use super::part::HitPart;
use super::trunk::trunk;
use crate::body::Layout;
use crate::creature::CreatureKind;
use crate::sheet::DragonForm;

/// The places on a kind's body at its usual size (`Layout::at_size`); none for
/// a kind whose body isn't laid out.
pub fn hit_parts(kind: CreatureKind) -> Vec<HitPart> {
    Layout::at_size(kind).map_or_else(Vec::new, |layout| parts_of(&layout))
}

/// The places on the body of one of this kind, in its own form if it is a dragon
/// (`sheet::DragonForm`): no wings to strike on one without any.
pub fn hit_parts_in(kind: CreatureKind, form: Option<DragonForm>) -> Vec<HitPart> {
    Layout::in_form(kind, form).map_or_else(Vec::new, |layout| parts_of(&layout))
}

/// The places on a body as laid out (at its real size, as `Layout::at_size`
/// gives it), heights from its own ground: a taur's person's parts above its
/// beast's.
pub fn parts_of(layout: &Layout) -> Vec<HitPart> {
    let mut parts = Vec::new();
    one_body(layout, &mut parts);
    if let Some(upper) = layout.upper_body() {
        one_body(&upper, &mut parts);
    }
    parts
}

fn one_body(layout: &Layout, parts: &mut Vec<HitPart>) {
    trunk(layout, parts);
    super::wings::wings(layout, parts);
    neck_and_head(layout, parts);
    limbs(layout, parts);
    tail(layout, parts);
}
