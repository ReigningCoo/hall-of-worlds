//! What a forming uses and gives: the clay the pot will weigh fired with
//! `CLAY_WASTE_PERCENT` on top (water dried out, trimmings), a temper item
//! for every `CLAY_PER_TEMPER` grams of it, and the Greenware work piece
//! (`craft::WorkForm` of the clay's body, at its first stage).

use super::{FormRefused, Forming, PotShape, form_materials, weight::fired_grams};
use crate::craft::{MaterialUse, WorkForm, WorkHistory, new_work_piece};
use crate::id::Id;
use crate::item::{Item, MadeAt, Quality};

/// Clay lost on the way, in percent of the fired pot: water dried out and
/// trimmings (Claude's first guess).
pub const CLAY_WASTE_PERCENT: u32 = 25;
/// Grams of clay a Sand or Grog tempers (Claude's first guess).
pub const CLAY_PER_TEMPER: u32 = 4000;

/// What a forming takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ClayUse {
    pub clay: MaterialUse,
    /// Temper items taken (none when untempered).
    pub temper: u32,
}

/// The clay and temper a forming takes, checked against what it was given.
/// The weight is that of the usual make, rolled from `rolls`
/// (`craft::finish_seed`).
pub fn clay_use(forming: &Forming, rolls: Id) -> Result<ClayUse, FormRefused> {
    let body = forming.body().ok_or(FormRefused::WrongClay)?;
    let grams = fired_grams(forming.draft, body, rolls).ok_or(FormRefused::NotMade)?;
    let clay = MaterialUse {
        grams,
        waste_percent: CLAY_WASTE_PERCENT,
    };
    let have = forming.clay.stock().map_or(0, |stock| stock.grams);
    if have < clay.taken() {
        return Err(FormRefused::TooLittle);
    }
    let temper = match forming.temper() {
        None => 0,
        Some(_) => clay.taken().div_ceil(CLAY_PER_TEMPER),
    };
    if forming.sand.max(forming.grog) < temper {
        return Err(FormRefused::TooLittleTemper);
    }
    Ok(ClayUse { clay, temper })
}

/// The Greenware `forming` makes at `quality` (rolled: `form_plan::rolled`),
/// weighed by `rolls` (as given to `clay_use`), with id `id` and history
/// `history`, from clay that gave `used`.
pub fn form(
    forming: &Forming,
    used: ClayUse,
    history: WorkHistory,
    quality: Quality,
    (rolls, id): (Id, Id),
    made_at: Option<MadeAt>,
) -> Result<Item, FormRefused> {
    let body = forming.body().ok_or(FormRefused::WrongClay)?;
    let form = WorkForm {
        becomes: forming.draft.kind,
        material: body,
        grams: used.clay.taken(),
        materials: form_materials(forming),
        history,
        stage: 1,
        construction: None,
        pattern: None,
        jewel: None,
        rolls: Some(rolls),
        pot: Some(PotShape::of(forming.draft)),
    };
    Ok(new_work_piece(form, quality, id, made_at))
}

impl WorkForm {
    /// Whether it is Greenware: a pot formed and not yet fired.
    pub fn is_greenware(&self) -> bool {
        self.material.category() == crate::material::Category::Ceramic && self.stage == 1
    }
}
