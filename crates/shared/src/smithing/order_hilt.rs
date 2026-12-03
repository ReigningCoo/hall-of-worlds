//! What a finishing order gives the Fit step for a handle, checked (smithing
//! plan PR 7): a carried plank and a carried piece of leather, only with a
//! Fit step, only for a whole weapon with a handle, each big enough for it
//! as finished from the blank (`hilt_use`).

use super::{
    Hilt, HiltOf, HiltRefused, HiltTaken, OrderRefused, SmithRefused, Step, completed, hilt_use,
};
use crate::craft::Draft;
use crate::id::{Id, stand_ins};
use crate::item::{Inventory, Item, Quality};
use crate::material::Material;
use crate::stock::Stock;

impl Inventory {
    /// The handle `hilt` makes for `piece` finished into `draft` by `steps`.
    pub(super) fn check_hilt(
        &self,
        hilt: Hilt,
        piece: &Item,
        draft: &Draft,
        steps: &[Step],
    ) -> Result<HiltTaken, OrderRefused> {
        if hilt.is_empty() {
            return Ok(HiltTaken::default());
        }
        if !steps.contains(&Step::Fit) {
            return Err(HiltRefused::NoFit.into());
        }
        let wood = self.hilt_stock(hilt.wood, Stock::Plank, HiltRefused::NotWood)?;
        let leather = self.hilt_stock(hilt.leather, Stock::Leather, HiltRefused::NotLeather)?;
        let of = HiltOf {
            wood: wood.map(|(material, _)| material),
            leather: leather.map(|(material, _)| material),
        };
        let mut ids = stand_ins();
        let ids = (Id::stand_in(0), None, &mut ids);
        let made = completed(
            piece,
            draft,
            steps,
            None,
            Quality::Common,
            self.creature,
            (ids.0, ids.1),
            ids.2,
        )
        .map_err(|_| SmithRefused::DraftUnfit)?;
        let need = hilt_use(&made, of).ok_or(HiltRefused::NoHandle)?;
        if need.wood == 0 && need.leather == 0 {
            return Err(HiltRefused::NoHandle.into());
        }
        let short = |have: Option<(Material, u32)>, need: u32| have.is_some_and(|(_, g)| g < need);
        if short(wood, need.wood) || short(leather, need.leather) {
            return Err(HiltRefused::TooLittle.into());
        }
        Ok(HiltTaken {
            of,
            wood: hilt.wood,
            leather: hilt.leather,
        })
    }

    /// A carried piece of `stock` named for a handle: its material and grams.
    fn hilt_stock(
        &self,
        id: Option<Id>,
        stock: Stock,
        wrong: HiltRefused,
    ) -> Result<Option<(Material, u32)>, OrderRefused> {
        let Some(id) = id else {
            return Ok(None);
        };
        let item = self.smith_piece(id)?;
        let form = item
            .stock()
            .filter(|form| form.stock == stock)
            .ok_or(wrong)?;
        Ok(Some((form.material, form.grams)))
    }
}
