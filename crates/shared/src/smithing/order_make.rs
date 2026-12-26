//! The two processes of a smithed item checked (smithing plan PR 3): an
//! ingot shaped into a draft's blank (its weight rolled from the ingot, and
//! kept with the blank so it is finished as it was weighed), and a blank
//! finished into its item with any quench, refused when that would weigh
//! more than the blank holds (`weigh.rs`).

use super::trap::{check_trap_finishing, smith_draft};
use super::{
    Blank, Hardware, Hilt, OrderRefused, SmithChecked, SmithInputs, SmithRefused, SmithStep,
    Smithy, Work, blank_grams, check_finishing, check_metal, check_shaping_of, check_work,
    grams_to_shape, holds_enough, ingot_use, key_lock, plan_smithing, run_seconds, steps_of,
    workable,
};
use crate::craft::{Draft, Quench, WorkHistory, first_roll, roll_id};
use crate::id::Id;
use crate::item::{Inventory, ItemKind, Quality};
use crate::skill::Skills;

impl Inventory {
    /// An ingot shaped into `draft`'s blank.
    pub(super) fn check_shape(
        &self,
        steps: Vec<SmithStep>,
        ingot: Id,
        draft: &Draft,
        smithy: &Smithy,
        skills: &Skills,
    ) -> Result<SmithChecked, OrderRefused> {
        if !draft.fits() {
            return Err(SmithRefused::DraftUnfit.into());
        }
        let draft = &smith_draft(draft)?;
        let blank = Blank::for_draft(draft).ok_or(SmithRefused::NotMade)?;
        let item = self.smith_piece(ingot)?;
        let (metal, have) = workable(item).ok_or(SmithRefused::NotIngot)?;
        let kinds = steps_of(&steps);
        check_shaping_of(blank, metal, &kinds)?;
        check_metal(draft.kind, metal)?;
        let (rolls, (grams, used)) = first_roll(roll_id([item]), |rolls| {
            let making = (blank, &kinds[..]);
            let grams = grams_to_shape(draft, making, metal, rolls, self.creature)
                .ok_or(SmithRefused::DraftUnfit)?;
            let used = ingot_use(blank, grams, &kinds);
            match used.taken() > have {
                true => Err(OrderRefused::TooLittle),
                false => Ok((grams, used)),
            }
        })?;
        let blank_grams = blank_grams(blank, grams);
        check_work(&steps, metal, blank_grams, smithy.heat)?;
        let before = WorkHistory::default();
        let product = blank.product_skill();
        let work = Work {
            steps: &steps,
            metal,
            materials: item.quality.unwrap_or(Quality::Common),
            before: &before,
            quench: None,
            draft: Some((draft, product)),
            folds: 0,
            forge: smithy.heat.forge,
        };
        let planned = plan_smithing(&work, skills);
        let seconds = run_seconds(&kinds, metal, blank_grams, 0, skills);
        Ok(SmithChecked {
            steps,
            inputs: SmithInputs::Shape {
                ingot: item.clone(),
                draft: *draft,
                blank,
                metal,
                rolls,
                used,
            },
            planned,
            seconds,
            product: Some(product),
        })
    }

    /// A blank finished into `draft`'s item, `quench` the bottle for its
    /// Harden step, `copy` the key a new key is filed to, `hilt` what its Fit
    /// step makes a handle of.
    pub(super) fn check_finish(
        &self,
        steps: Vec<SmithStep>,
        (piece, quench, copy, hilt): (Id, Option<Id>, Option<Id>, Hilt),
        draft: &Draft,
        smithy: &Smithy,
        skills: &Skills,
    ) -> Result<SmithChecked, OrderRefused> {
        if !draft.fits() {
            return Err(SmithRefused::DraftUnfit.into());
        }
        let draft = &smith_draft(draft)?;
        let item = self.smith_piece(piece)?;
        let work_form = item.work().ok_or(SmithRefused::WrongPiece)?;
        let blank = Blank::of_piece(work_form).ok_or(SmithRefused::WrongPiece)?;
        if draft.kind != work_form.becomes {
            return Err(SmithRefused::WrongPiece.into());
        }
        let liquid = match quench {
            None => None,
            Some(id) if id == piece => return Err(OrderRefused::NotCarried),
            Some(id) => {
                let bottle = self.smith_piece(id)?;
                Some((Quench::of(bottle).ok_or(OrderRefused::QuenchLiquid)?, id))
            }
        };
        let kinds = steps_of(&steps);
        let metal = work_form.material;
        let quenching = liquid.as_ref().map(|(liquid, _)| liquid);
        check_finishing(blank, metal, &kinds, quenching)?;
        check_metal(draft.kind, metal)?;
        if let Some(hardware) = Hardware::of(draft.kind) {
            hardware.check_finishing(&kinds)?;
        }
        check_trap_finishing(draft, &kinds)?;
        let lock = self.key_to_copy(draft.kind, piece, copy)?;
        let hilt = self.check_hilt(hilt, item, draft, &kinds)?;
        match holds_enough((blank, item), draft, &kinds, self.creature) {
            Some(true) => {}
            Some(false) => return Err(SmithRefused::BlankTooSmall.into()),
            None => return Err(SmithRefused::DraftUnfit.into()),
        }
        check_work(&steps, metal, work_form.grams, smithy.heat)?;
        let product = blank.product_skill();
        let work = Work {
            steps: &steps,
            metal,
            materials: work_form.materials,
            before: &work_form.history,
            quench: quenching,
            draft: Some((draft, product)),
            folds: 0,
            forge: smithy.heat.forge,
        };
        let planned = plan_smithing(&work, skills);
        let seconds = run_seconds(&kinds, metal, work_form.grams, 0, skills);
        Ok(SmithChecked {
            steps,
            inputs: SmithInputs::Finish {
                piece: item.clone(),
                draft: *draft,
                quench: liquid,
                lock,
                hilt,
            },
            planned,
            seconds,
            product: Some(product),
        })
    }

    /// The lock a key being finished is filed to: a carried key's, other
    /// than the blank; none for anything else.
    fn key_to_copy(
        &self,
        kind: ItemKind,
        piece: Id,
        copy: Option<Id>,
    ) -> Result<Option<Id>, OrderRefused> {
        match (kind, copy) {
            (ItemKind::Key, Some(id)) if id != piece => {
                let key = self.smith_piece(id)?;
                key_lock(key).map(Some).ok_or(OrderRefused::KeyToCopy)
            }
            (ItemKind::Key, _) => Err(OrderRefused::KeyToCopy),
            (_, Some(_)) => Err(OrderRefused::KeyToCopy),
            (_, None) => Ok(None),
        }
    }
}
