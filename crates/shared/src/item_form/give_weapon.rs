//! Give Item's blades and blunt weapons (`give_form_to`'s arms for them): the
//! metal asked for, and limits, which may make one another family's kind.

use super::give::{set_blade, set_blunt};
use super::request::{Field, Refused, RollRequest};
use super::{ItemForm, Limits};
use crate::creature::Size;
use crate::item::{Item, Quality};
use crate::rng::Rng;
use crate::{blade, blunt};

/// What a request's limits are, with the material asked for and the size it
/// must be (whose size to make it nearest).
fn limits_of(request: &RollRequest, size: Option<Size>) -> Limits {
    let limits = Limits {
        metal: request.material,
        ..request.limits.unwrap_or(Limits::NONE)
    };
    Limits {
        wielder: limits.wielder.or(size),
        ..limits
    }
}

/// A blade's form and size, or `None` when it was set already within limits,
/// as another family's kind perhaps.
pub(super) fn blade_form_to(
    item: &mut Item,
    family: blade::Family,
    size: Option<Size>,
    rng: &mut Rng,
    quality: Quality,
    request: &RollRequest,
) -> Result<Option<(ItemForm, Size)>, Refused> {
    if (request.material).is_some_and(|metal| !blade::takes_blade_metal(quality, metal)) {
        return Err(Refused(Field::Material));
    }
    let limits = limits_of(request, size);
    if request.limits.is_some() {
        let rolled = blade::roll_blade_within(rng, family, quality, &limits);
        set_blade(item, rolled.ok_or(Refused(Field::Limits))?);
        return Ok(None);
    }
    let size = size.unwrap_or(Size::Medium);
    let limits = Limits {
        wielder: None,
        ..limits
    };
    let form = blade::roll_blade_at_within(rng, family, quality, size, &limits)
        .ok_or(Refused(Field::Material))?;
    Ok(Some((ItemForm::Blade(Box::new(form)), size)))
}

/// A blunt weapon's form and size, its head of the material asked for, or
/// `None` when it was set already within limits.
pub(super) fn blunt_form_to(
    item: &mut Item,
    family: blunt::Family,
    size: Option<Size>,
    rng: &mut Rng,
    quality: Quality,
    request: &RollRequest,
) -> Result<Option<(ItemForm, Size)>, Refused> {
    if (request.material).is_some_and(|wanted| !blunt::head_materials(family).contains(&wanted)) {
        return Err(Refused(Field::Material));
    }
    let limits = limits_of(request, size);
    if request.limits.is_some() {
        let rolled = blunt::roll_blunt_within(rng, family, quality, &limits);
        set_blunt(item, rolled.ok_or(Refused(Field::Limits))?);
        return Ok(None);
    }
    let size = size.unwrap_or(Size::Medium);
    let limits = Limits {
        wielder: None,
        ..limits
    };
    let form = blunt::roll_blunt_at_within(rng, family, quality, size, &limits)
        .ok_or(Refused(Field::Material))?;
    Ok(Some((ItemForm::Blunt(Box::new(form)), size)))
}
