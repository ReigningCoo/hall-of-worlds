//! Ingots from ingots checked (smithing plan PR 3): two welded and folded
//! into a pattern-welded one, or melted together in the Crucible into
//! bronze, brass or (iron with kindling) steel.

use super::{
    ALLOY_STEPS, OrderRefused, SmithChecked, SmithInputs, SmithRefused, SmithStep, Smithy, Work,
    alloy_of, check_weld, check_work, ingot_of, pattern_steps, plan_smithing, run_seconds,
    steel_kindling, steps_of, welded,
};
use crate::craft::{WorkHistory, moved};
use crate::id::Id;
use crate::item::{Inventory, Item, ItemKind, Quality};
use crate::skill::Skills;

/// The poorer quality of two items (none as Common).
fn least(a: &Item, b: Option<&Item>) -> Quality {
    let quality = |item: &Item| item.quality.unwrap_or(Quality::Common);
    b.map_or(quality(a), |b| quality(a).min(quality(b)))
}

impl Inventory {
    /// Two ingots welded and folded `folds` times.
    pub(super) fn check_welding(
        &self,
        steps: Vec<SmithStep>,
        (a, b): (Id, Id),
        folds: u8,
        smithy: &Smithy,
        skills: &Skills,
    ) -> Result<SmithChecked, OrderRefused> {
        if a == b {
            return Err(OrderRefused::NotCarried);
        }
        let (a, b) = (self.smith_piece(a)?, self.smith_piece(b)?);
        let kinds = steps_of(&steps);
        check_weld(a, b, &kinds, folds)?;
        let (one, two) = (ingot_of(a).unwrap(), ingot_of(b).unwrap());
        let (metal, _) = welded(one, two, folds);
        let grams = one.1 + two.1;
        check_work(&steps, metal, grams, smithy.heat)?;
        let before = WorkHistory::default();
        let work = Work {
            steps: &steps,
            metal,
            materials: moved(least(a, Some(b)), pattern_steps(folds)),
            before: &before,
            quench: None,
            draft: None,
            folds,
            forge: smithy.heat.forge,
        };
        Ok(SmithChecked {
            planned: plan_smithing(&work, skills),
            seconds: run_seconds(&kinds, metal, grams, folds, skills),
            steps,
            inputs: SmithInputs::Weld {
                a: a.clone(),
                b: b.clone(),
                folds,
            },
            product: None,
        })
    }

    /// Ingots melted together in the Crucible (`b` none: iron with
    /// `kindling` into steel).
    pub(super) fn check_alloying(
        &self,
        steps: Vec<SmithStep>,
        (a, b): (Id, Option<Id>),
        kindling: Option<Id>,
        smithy: &Smithy,
        skills: &Skills,
    ) -> Result<SmithChecked, OrderRefused> {
        let kinds = steps_of(&steps);
        if let Some(&stray) = kinds.iter().find(|step| !ALLOY_STEPS.contains(step)) {
            return Err(SmithRefused::StepNotHere(stray).into());
        }
        if b == Some(a) {
            return Err(OrderRefused::NotCarried);
        }
        let a = self.smith_piece(a)?;
        let b = b.map(|b| self.smith_piece(b)).transpose()?;
        let one = ingot_of(a).ok_or(SmithRefused::NotIngot)?;
        let two = b
            .map(|b| ingot_of(b).ok_or(SmithRefused::NotIngot))
            .transpose()?;
        let pieces = match kindling {
            Some(id) => {
                let stack = self.smith_piece(id)?;
                if stack.kind != ItemKind::Kindling {
                    return Err(OrderRefused::NotCarried);
                }
                stack.count()
            }
            None => 0,
        };
        let metal = alloy_of(one, two, pieces).map_err(OrderRefused::Alloy)?;
        let burnt = match two {
            Some(_) => None,
            None => kindling.map(|id| (id, steel_kindling(one.1))),
        };
        let grams = one.1 + two.map_or(0, |two| two.1);
        check_work(&steps, metal, grams, smithy.heat)?;
        let before = WorkHistory::default();
        let work = Work {
            steps: &steps,
            metal,
            materials: least(a, b),
            before: &before,
            quench: None,
            draft: None,
            folds: 0,
            forge: smithy.heat.forge,
        };
        Ok(SmithChecked {
            planned: plan_smithing(&work, skills),
            seconds: run_seconds(&kinds, metal, grams, 0, skills),
            steps,
            inputs: SmithInputs::Alloy {
                a: a.clone(),
                b: b.cloned(),
                kindling: burnt,
                metal,
            },
            product: None,
        })
    }
}
