//! What a firing uses and gives: the glaze the fired pot takes
//! (`Glazing::needed`), and the pot itself, finished from its Greenware
//! (`craft::finish`, so its options are the draft's the wheel decided, of
//! the clay's body, made empty).

use super::{
    FireRefused, Firing,
    weight::{finishing_draft, fired_grams},
};
use crate::craft::{FinishRefused, finish};
use crate::creature::CreatureKind;
use crate::id::Id;
use crate::item::{Item, MadeAt, Quality};
use crate::ware::Finish;

/// What a firing takes besides the pot.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GlazeUse {
    /// Glaze items taken: pots, Ash or Salt.
    pub glaze: u32,
    /// Copper Oxides taken.
    pub colourant: u32,
}

/// The glaze a firing takes, checked against what it was given.
pub fn fire_use(firing: &Firing) -> Result<GlazeUse, FireRefused> {
    let Some(glazing) = firing.glazing() else {
        return Ok(GlazeUse::default());
    };
    let body = firing.body().ok_or(FireRefused::NotGreenware)?;
    let grams = fired_grams(firing.draft, body, firing.greenware.rolls_from())
        .ok_or(FireRefused::NotMade)?;
    let used = GlazeUse {
        glaze: glazing.needed(grams),
        colourant: glazing.colourant(),
    };
    let glaze = firing.glaze.map_or(0, |item| item.count);
    let colourant = firing.colourant.map_or(0, |item| item.count);
    match glaze < used.glaze || colourant < used.colourant {
        true => Err(FireRefused::TooLittleGlaze),
        false => Ok(used),
    }
}

/// The pot `firing` makes at `quality` (rolled: `craft::outcome` on
/// `plan_firing`); made for `wearer`.
pub fn fire(
    firing: &Firing,
    quality: Quality,
    wearer: CreatureKind,
    made_at: Option<MadeAt>,
    new_id: &mut impl FnMut() -> Id,
) -> Result<Item, FinishRefused> {
    let work = firing.work().ok_or(FinishRefused::NotWorkPiece)?;
    let draft = finishing_draft(firing.draft, work.material);
    let id = new_id();
    let mut item = finish(
        firing.greenware,
        &draft,
        quality,
        wearer,
        id,
        made_at,
        new_id,
    )?;
    if let Some(glazing) = firing.glazing() {
        item.set_finish(Finish::Glaze(glazing));
    }
    Ok(item)
}
