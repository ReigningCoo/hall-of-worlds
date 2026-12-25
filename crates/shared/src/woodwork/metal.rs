//! Metal parts in a making (woodwork plan PR 10): checking them against the
//! product and draft, the draft a fitted product is finished from (the
//! heads', hoops' or weapon's own), what they weigh, and what they change on
//! the finished item (a head's whole weapon hafted, haft fittings, a shield's
//! boss and rim).

use super::{Fit, MakeRefused, Product, part_form};
use crate::blunt;
use crate::craft::Draft;
use crate::item::{Item, ItemKind};
use crate::item_form::{ItemForm, RollRequest};
use crate::material::Material;
use crate::part::{Fitting, PartForm};
use crate::ranged::{Ammo, AmmoMake};
use crate::shield::{Boss, Rim};

/// Checks the metal parts `metal` for `product` made from `draft`: its own
/// in order, then extras it may take, each once, each enough of a count,
/// each suiting the draft.
pub fn check_metal(product: &Product, draft: &Draft, metal: &[&Item]) -> Result<(), MakeRefused> {
    if metal.len() < product.metal.len() {
        return Err(MakeRefused::MetalCount);
    }
    let head = metal.first().and_then(|item| part_form(item));
    for (at, item) in metal.iter().enumerate() {
        let fit = Fit::of(item).ok_or(MakeRefused::WrongMetal(at))?;
        let wanted = match product.metal.get(at) {
            Some(&own) => own == fit,
            None => {
                product.extras.contains(&fit)
                    && !(metal[..at].iter()).any(|o| Fit::of(o) == Some(fit))
            }
        };
        if !wanted || !suits(draft, part_form(item), fit, head) {
            return Err(MakeRefused::WrongMetal(at));
        }
        if item.count() < product.uses_of(fit) {
            return Err(MakeRefused::MetalCount);
        }
    }
    Ok(())
}

/// Whether a part suits the draft: heads the head asked, hoops the size
/// asked, a weapon head or prod of the draft's kind, haft fittings the
/// head's weapon takes.
fn suits(draft: &Draft, part: Option<&PartForm>, fit: Fit, head: Option<&PartForm>) -> bool {
    let asked = draft.request.ammo.and_then(|make| make.head);
    match part {
        Some(PartForm::Arrowheads { head, .. } | PartForm::BoltHeads { head, .. }) => {
            asked.is_none_or(|asked| asked == *head)
        }
        Some(PartForm::CaskHoops { size, .. }) => {
            draft.request.cask_size.is_none_or(|asked| asked == *size)
        }
        Some(PartForm::Head(fitted) | PartForm::Prod(fitted)) => fitted.becomes == draft.kind,
        _ => {
            let weapon = head.and_then(PartForm::fitted).map(|fitted| &fitted.weapon);
            match fit {
                Fit::Fitting(Fitting::Ferrule | Fitting::ButtSpike) => {
                    matches!(weapon, Some(ItemForm::Blunt(_)))
                }
                Fit::Fitting(Fitting::Langets) => {
                    matches!(weapon, Some(ItemForm::Blunt(_) | ItemForm::Blade(_)))
                }
                _ => true,
            }
        }
    }
}

/// The draft a product with metal parts is finished from: ammunition with
/// the heads' head, a cask of the hoops' size, a hafted weapon as its head
/// was shaped (its kind and size, rolled in its metal, then replaced by
/// `fit_metal`).
pub fn fitted_draft(mut draft: Draft, metal: &[&Item]) -> Draft {
    for part in metal.iter().filter_map(|item| part_form(item)) {
        match part {
            PartForm::Arrowheads { head, .. } | PartForm::BoltHeads { head, .. } => {
                let ammo = (draft.request.ammo.map(|make| make.ammo))
                    .or_else(|| Ammo::of_kind(draft.kind).first().map(|&(ammo, _)| ammo));
                if let Some(ammo) = ammo {
                    draft.request.ammo = Some(AmmoMake {
                        ammo,
                        head: Some(*head),
                        damaged: false,
                    });
                }
            }
            PartForm::CaskHoops { size, .. } => draft.request.cask_size = Some(*size),
            PartForm::Head(fitted) | PartForm::Prod(fitted) => {
                draft = Draft {
                    kind: fitted.becomes,
                    size: Some(fitted.size),
                    request: RollRequest {
                        material: fitted.metal(),
                        ..RollRequest::NONE
                    },
                };
            }
            _ => {}
        }
    }
    draft
}

/// The material a product is rolled in: a hafted weapon's head metal, else
/// its wood's (`Product::made_of`).
pub fn material_for(product: &Product, wood: Material, metal: &[&Item]) -> Material {
    let fitted = metal
        .iter()
        .filter_map(|item| part_form(item)?.fitted())
        .next();
    match fitted.and_then(|fitted| fitted.metal()) {
        Some(head) if product.from_fitted() => head,
        _ => product.made_of(wood),
    }
}

/// What the metal parts one run takes weigh, in grams.
pub fn metal_grams(product: &Product, metal: &[&Item]) -> u32 {
    (metal.iter())
        .filter_map(|item| Some((part_form(item)?, Fit::of(item)?)))
        .map(|(part, fit)| part.grams() * product.uses_of(fit))
        .sum()
}

/// What the metal parts change on the finished `item` of `wood`: a head's
/// or prod's whole weapon given its haft or stock (and the part's quench and
/// pattern),
/// haft fittings, a shield's boss and rim.
pub fn fit_metal(item: &mut Item, wood: Material, metal: &[&Item]) {
    for part in metal {
        match (part_form(part), &mut item.form) {
            (Some(PartForm::Head(fitted) | PartForm::Prod(fitted)), _) => {
                item.form = Some(fitted.with_wood(wood));
                item.made.size = fitted.size;
                if item.quenched.is_none() {
                    item.quenched = part.quenched;
                }
                item.pattern = part.pattern;
            }
            (Some(PartForm::Fittings { fitting, metal }), Some(form)) => {
                fit_fitting(form, *fitting, *metal);
            }
            _ => {}
        }
    }
}

/// One fitting on a finished form.
fn fit_fitting(form: &mut ItemForm, fitting: Fitting, metal: Material) {
    match (form, fitting) {
        (ItemForm::Blunt(blunt), Fitting::Ferrule) => {
            blunt.fittings = blunt.fittings.with(blunt::Fitting::Ferrule);
        }
        (ItemForm::Blunt(blunt), Fitting::ButtSpike) => {
            blunt.fittings = blunt.fittings.with(blunt::Fitting::ButtSpike);
        }
        (ItemForm::Blunt(blunt), Fitting::Langets) => {
            blunt.fittings = blunt.fittings.with(blunt::Fitting::Langets);
        }
        (ItemForm::Blade(blade), Fitting::Langets) => blade.langets = true,
        (ItemForm::Shield(shield), Fitting::ShieldBoss) if shield.boss == Boss::None => {
            shield.boss = Boss::Domed;
        }
        (ItemForm::Shield(shield), Fitting::ShieldRim) => {
            shield.rim = match metal {
                Material::Bronze | Material::Brass | Material::Copper => Rim::Bronze,
                _ => Rim::Iron,
            };
        }
        _ => {}
    }
}

/// Whether a kind is made from a weapon head (hafted).
pub fn is_hafted(kind: ItemKind) -> bool {
    crate::part::HeadOf::of(kind).is_some()
}
