//! What a finishing order gives the Fit step, checked: for a whole weapon a
//! carried plank and a carried piece of leather for its handle (smithing
//! plan PR 7), each big enough for it as finished from the blank
//! (`hilt_use`); for armour its `Fitting` (PRs 8 and 9): plate's Strap
//! parts (leatherwork plan PR 5) and rivets, scales' backing of leather or cloth and rivets, lamellae's laces,
//! ring mail's leather, enough for it (`fitting_use`). Only with a Fit step.

use super::{
    Fitting, Hilt, HiltOf, HiltRefused, HiltTaken, OrderRefused, SmithRefused, Step, backed,
    completed, fitting_use, hilt_use,
};
use crate::armour::torso::Backing;
use crate::craft::Draft;
use crate::id::{Id, stand_ins};
use crate::item::{Inventory, Item, ItemKind, Quality};
use crate::material::Material;
use crate::stock::Stock;

/// A carried stack's material, grams and stock, perhaps.
type Have = Option<(Material, u32, Stock)>;

impl Inventory {
    /// What `hilt` gives `piece` finished into `draft` by `steps`; armour's
    /// fitting goes by its blank's construction, whatever the draft leaves
    /// open.
    pub(super) fn check_hilt(
        &self,
        hilt: Hilt,
        piece: &Item,
        draft: &Draft,
        steps: &[Step],
    ) -> Result<HiltTaken, OrderRefused> {
        let mut built = *draft;
        let own = piece.work().and_then(|work| work.construction);
        built.request.construction = own.or(draft.request.construction);
        let fitting = Fitting::of(&built);
        if hilt.is_empty() && fitting.is_none() {
            return Ok(HiltTaken::default());
        }
        if !steps.contains(&Step::Fit) {
            return Err(HiltRefused::NoFit.into());
        }
        let wood = self.hilt_stock(hilt.wood, &[Stock::Plank], HiltRefused::NotWood)?;
        let leathers: &[Stock] = match fitting.is_some_and(Fitting::takes_cloth) {
            true => &[Stock::Leather, Stock::Cloth],
            false => &[Stock::Leather],
        };
        let strapped = fitting == Some(Fitting::Straps);
        let leather = match strapped {
            true => None,
            false => self.hilt_stock(hilt.leather, leathers, HiltRefused::NotLeather)?,
        };
        let straps = match strapped {
            true => self.straps(hilt.leather)?,
            false => None,
        };
        let of = HiltOf {
            wood: wood.map(|(material, ..)| material),
            leather: leather.map(|(material, ..)| material),
        };
        let made = self.as_finished(piece, draft, steps)?;
        let backing = match fitting {
            Some(fitting) => self.check_fitting(hilt, made, fitting, wood, (leather, straps))?,
            None => {
                check_handle(hilt, &made, of, wood, leather)?;
                None
            }
        };
        Ok(HiltTaken {
            of,
            wood: hilt.wood,
            leather: hilt.leather,
            rivets: hilt.rivets,
            fitting,
            backing,
        })
    }

    /// Armour's fitting: plate's Strap parts, or its leather (or a scale
    /// coat's cloth) given, rivets given if it takes them and not otherwise,
    /// no wood, enough of each; a scale coat's backing, if its grid allows
    /// it.
    fn check_fitting(
        &self,
        hilt: Hilt,
        mut made: Item,
        fitting: Fitting,
        wood: Have,
        (leather, straps): (Have, Option<u32>),
    ) -> Result<Option<Backing>, OrderRefused> {
        if wood.is_some() || (hilt.rivets.is_some() && !fitting.riveted()) {
            return Err(HiltRefused::Unused.into());
        }
        let rivets = match fitting.riveted() {
            true => self.rivets(hilt.rivets)?,
            false => Some(0),
        };
        let need = fitting_use(&made, fitting);
        if fitting == Fitting::Straps {
            let (Some(straps), Some(rivets)) = (straps, rivets) else {
                return Err(HiltRefused::NeedsStraps.into());
            };
            if straps < need.straps || rivets < need.rivets {
                return Err(HiltRefused::TooLittle.into());
            }
            return Ok(None);
        }
        let (Some((_, grams, stock)), Some(rivets)) = (leather, rivets) else {
            return Err(HiltRefused::NeedsStraps.into());
        };
        if grams < need.leather || rivets < need.rivets {
            return Err(HiltRefused::TooLittle.into());
        }
        if fitting != Fitting::Backing {
            return Ok(None);
        }
        let backing = match stock {
            Stock::Cloth => Backing::Cloth,
            _ => Backing::Leather,
        };
        if !backed(&mut made, backing) {
            return Err(HiltRefused::Backing.into());
        }
        Ok(Some(backing))
    }

    /// `piece` as `draft` finished from it at Common, for what it takes.
    fn as_finished(
        &self,
        piece: &Item,
        draft: &Draft,
        steps: &[Step],
    ) -> Result<Item, OrderRefused> {
        let made = completed(
            piece,
            draft,
            steps,
            None,
            Quality::Common,
            self.creature,
            (Id::stand_in(0), None),
            &mut stand_ins(),
        );
        Ok(made.map_err(|_| SmithRefused::DraftUnfit)?)
    }

    /// A carried piece of one of `stocks` named for a handle or fitting: its
    /// material, grams and stock.
    fn hilt_stock(
        &self,
        id: Option<Id>,
        stocks: &[Stock],
        wrong: HiltRefused,
    ) -> Result<Have, OrderRefused> {
        let Some(id) = id else {
            return Ok(None);
        };
        let item = self.smith_piece(id)?;
        let form = item
            .stock()
            .filter(|form| stocks.contains(&form.stock))
            .ok_or(wrong)?;
        Ok(Some((form.material, form.grams, form.stock)))
    }

    /// How many Strap parts the carried stack named holds.
    fn straps(&self, id: Option<Id>) -> Result<Option<u32>, OrderRefused> {
        let Some(id) = id else {
            return Ok(None);
        };
        let item = self.smith_piece(id)?;
        if item.kind != ItemKind::Strap {
            return Err(HiltRefused::NotStraps.into());
        }
        Ok(Some(item.count()))
    }

    /// How many rivets the carried stack named holds.
    fn rivets(&self, id: Option<Id>) -> Result<Option<u32>, OrderRefused> {
        let Some(id) = id else {
            return Ok(None);
        };
        let item = self.smith_piece(id)?;
        if item.kind != ItemKind::Rivets {
            return Err(HiltRefused::NotRivets.into());
        }
        Ok(Some(item.count()))
    }
}

/// A whole weapon's handle: no rivets, a handle to fit, enough of each.
fn check_handle(
    hilt: Hilt,
    made: &Item,
    of: HiltOf,
    wood: Have,
    leather: Have,
) -> Result<(), OrderRefused> {
    if hilt.rivets.is_some() {
        return Err(HiltRefused::Unused.into());
    }
    let need = hilt_use(made, of).ok_or(HiltRefused::NoHandle)?;
    if need.wood == 0 && need.leather == 0 {
        return Err(HiltRefused::NoHandle.into());
    }
    let short = |have: Have, need: u32| have.is_some_and(|(_, g, _)| g < need);
    if short(wood, need.wood) || short(leather, need.leather) {
        return Err(HiltRefused::TooLittle.into());
    }
    Ok(())
}
