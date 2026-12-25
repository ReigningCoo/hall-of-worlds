//! Give Item's blades and blunt weapons (`give_form_to`'s arms for them): the
//! metal asked for, and limits, which may make one another family's kind when no
//! size is asked for.

use super::give::{set_blade, set_blunt};
use super::request::{Field, Refused, RollRequest};
use super::{ItemForm, Limits};
use crate::creature::Size;
use crate::item::{Item, Quality};
use crate::rng::Rng;
use crate::{blade, blunt};

/// What a request's limits are, with the material asked for.
fn limits_of(request: &RollRequest) -> Limits {
    Limits {
        metal: request.material,
        ..request.limits.unwrap_or(Limits::NONE)
    }
}

/// What can't be met when nothing rolled keeps to `request`.
fn unmet(request: &RollRequest) -> Refused {
    Refused(match request.limits {
        Some(_) => Field::Limits,
        None => Field::Material,
    })
}

/// A blade's form and size: of the family and size asked for, whatever its
/// limits, or refused. With limits but no size, the nearest that keeps to them,
/// perhaps another family's kind or size, which is set already (`None`).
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
    let limits = limits_of(request);
    if size.is_none() && request.limits.is_some() {
        let rolled = blade::roll_blade_within(rng, family, quality, &limits);
        set_blade(item, rolled.ok_or(Refused(Field::Limits))?);
        return Ok(None);
    }
    let size = size.unwrap_or(Size::Medium);
    let form = blade::roll_blade_at_within(rng, family, quality, size, &limits)
        .ok_or_else(|| unmet(request))?;
    Ok(Some((ItemForm::Blade(Box::new(form)), size)))
}

/// A blunt weapon's form and size, its head of the material asked for, by the
/// same rules (`blade_form_to`).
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
    let limits = limits_of(request);
    if size.is_none() && request.limits.is_some() {
        let rolled = blunt::roll_blunt_within(rng, family, quality, &limits);
        set_blunt(item, rolled.ok_or(Refused(Field::Limits))?);
        return Ok(None);
    }
    let size = size.unwrap_or(Size::Medium);
    let form = blunt::roll_blunt_at_within(rng, family, quality, size, &limits)
        .ok_or_else(|| unmet(request))?;
    Ok(Some((ItemForm::Blunt(Box::new(form)), size)))
}
