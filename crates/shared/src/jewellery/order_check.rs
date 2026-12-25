//! An order checked against what is carried and where (jewellery plan PR
//! 3): both sides use it, the server before each run and when it lands.
//! The rules themselves are `JewelWork::check`, `uses` and `plan_jewellery`,
//! and a finished piece must be one that can be made at its planned quality.

use super::{
    JewelJob, JewelRefused, JewelStep, JewelUses, JewelWork, JewelleryOrder, Jewelshop, made_item,
    plan_jewellery, row_histories, uses,
};
use crate::craft::{Draft, FinishRefused, Planned, Quench, WorkHistory, first_roll, roll_id};
use crate::creature::CreatureKind;
use crate::id::{Id, stand_ins};
use crate::item::{Inventory, Item};
use crate::skill::Skills;

/// Why an order can't be run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum JewelOrderRefused {
    /// A step's tool is nowhere to hand.
    NoTool(super::Tool),
    /// Something named isn't carried, or is named twice.
    NotCarried,
    /// The abrasive is neither carried nor in the Lapidary Wheel's storage.
    NoAbrasive,
    /// The potion isn't a bottle of a potion.
    Potion,
    Work(JewelRefused),
}

/// One run of an order checked, owning what `JewelWork` borrows.
#[derive(Clone, Debug)]
pub struct JewelChecked {
    pub draft: Option<Draft>,
    /// What it is rolled from (`craft::roll_id`, or a strand's own rolls): the
    /// same item weighed here, shown on the panel and made.
    pub rolls: Id,
    pub steps: Vec<JewelStep>,
    /// The pieces in each row, the gems and the abrasive, as they are now:
    /// each one alone, off the top of a stack (`Inventory::take_named`).
    pub top: Option<Item>,
    pub bottom: Option<Item>,
    pub gems: Vec<Item>,
    pub abrasive: Option<Item>,
    /// Whether the abrasive lies in the Lapidary Wheel's storage.
    pub abrasive_stored: bool,
    pub cut: Option<crate::item_form::Cut>,
    /// The potion and the bottle it comes from.
    pub potion: Option<(Quench, Id)>,
    pub shop_heat: super::Heat,
    pub bench: bool,
    pub lapidary: bool,
    pub job: JewelJob,
    /// What it takes.
    pub uses: JewelUses,
    pub planned: Planned,
    /// Each row's own history, for the blanks of a making not finished.
    pub histories: [WorkHistory; 2],
    /// Who works (`JewelWork::wearer`).
    pub wearer: CreatureKind,
}

impl JewelChecked {
    /// The work, for the rules.
    pub fn with_work<R>(&self, f: impl FnOnce(&JewelWork) -> R) -> R {
        let gems: Vec<&Item> = self.gems.iter().collect();
        f(&JewelWork {
            draft: self.draft.as_ref(),
            steps: &self.steps,
            top: self.top.as_ref(),
            bottom: self.bottom.as_ref(),
            gems: &gems,
            abrasive: self.abrasive.as_ref(),
            cut: self.cut,
            potion: self.potion.as_ref().map(|(quench, _)| quench.clone()),
            heat: self.shop_heat,
            bench: self.bench,
            lapidary: self.lapidary,
            wearer: self.wearer,
        })
    }

    /// Whether a chain is linked (`run_seconds`' `chain`).
    pub fn links_chain(&self) -> bool {
        use super::{Blank, Lane};
        matches!(
            self.job,
            JewelJob::Make {
                top: Lane::Cast(Blank::Chain) | Lane::Blank(Blank::Chain),
                ..
            }
        )
    }

    /// How slowly a gem is cut, if one is.
    pub fn cutting(&self) -> Option<super::Cutting> {
        match self.job {
            JewelJob::Cut { cutting, .. } => Some(cutting),
            _ => None,
        }
    }
}

/// Refuses a making whose design can't be kept to at its least quality, such
/// as more settings than a poor ring can have; luck only makes it better,
/// which only allows more.
fn can_be_made(
    work: &JewelWork,
    job: &JewelJob,
    used: &JewelUses,
    planned: &Planned,
    rolls: Id,
) -> Result<(), JewelRefused> {
    let JewelJob::Make {
        finishing: true, ..
    } = job
    else {
        return Ok(());
    };
    let done = (&planned.history, planned.quality);
    let new_id = &mut stand_ins();
    match made_item(work, job, used, done, work.wearer, rolls, None, new_id) {
        Ok(_) => Ok(()),
        Err(FinishRefused::Request(refused)) => Err(JewelRefused::Request(refused)),
        Err(_) => Err(JewelRefused::DraftUnfit),
    }
}

impl Inventory {
    /// A carried piece named, if any: one of a stack, its top. Never one
    /// worn: it is taken off first.
    fn jewel_piece(&self, id: Option<Id>) -> Result<Option<Item>, JewelOrderRefused> {
        let piece = |id| self.carried_piece(id).filter(|_| !self.is_worn(id));
        id.map(|id| piece(id).map(Item::one_off))
            .map(|piece| piece.ok_or(JewelOrderRefused::NotCarried))
            .transpose()
    }

    /// Checks one run of `order` at `shop` for a jeweller with `skills`.
    pub fn check_jewellery(
        &self,
        order: &JewelleryOrder,
        shop: &Jewelshop,
        skills: &Skills,
    ) -> Result<JewelChecked, JewelOrderRefused> {
        let named = order.named();
        if !crate::craft::order_fits(order.steps.len(), named.len())
            || crate::craft::named_twice(&named)
        {
            return Err(JewelOrderRefused::NotCarried);
        }
        let mut steps = Vec::new();
        for &(tool, row) in &order.steps {
            let step = self.jewel_tool(tool, row, shop);
            steps.push(step.ok_or(JewelOrderRefused::NoTool(tool))?);
        }
        let potion = match self.jewel_piece(order.potion)? {
            None => None,
            Some(bottle) => match Quench::of(&bottle) {
                Some(quench @ Quench::Potion(_)) => Some((quench, bottle.id)),
                _ => return Err(JewelOrderRefused::Potion),
            },
        };
        let (abrasive, abrasive_stored) = match order.abrasive {
            None => (None, false),
            Some(id) => match self.carried_piece(id) {
                Some(piece) => (Some(piece.clone()), false),
                None => match shop.storage.iter().find(|item| item.id == id) {
                    Some(stored) => (Some(stored.clone()), true),
                    None => return Err(JewelOrderRefused::NoAbrasive),
                },
            },
        };
        let gems = (order.gems.iter())
            .map(|&id| self.carried_piece(id).map(Item::one_off))
            .collect::<Option<Vec<Item>>>()
            .ok_or(JewelOrderRefused::NotCarried)?;
        let (top, bottom) = (
            self.jewel_piece(order.top)?,
            self.jewel_piece(order.bottom)?,
        );
        // A strand cast before is weighed again by the rolls it was cast by.
        let before = top.as_ref().and_then(Item::work);
        let rolls = before.and_then(|work| work.rolls);
        let mut checked = JewelChecked {
            draft: order.draft,
            rolls: rolls.unwrap_or_else(|| roll_id(top.iter().chain(&bottom))),
            steps,
            top,
            bottom,
            gems,
            abrasive,
            abrasive_stored,
            cut: order.cut,
            potion,
            shop_heat: shop.heat,
            bench: shop.at_bench(),
            lapidary: shop.lapidary,
            job: JewelJob::Reset,
            uses: JewelUses::default(),
            planned: Planned {
                chance: 0,
                history: Default::default(),
                quality: crate::item::Quality::Common,
            },
            histories: Default::default(),
            wearer: self.creature,
        };
        let (job, rolls, used, planned) = checked
            .with_work(|work| {
                let job = work.check()?;
                let (rolls, used) = first_roll(checked.rolls, |rolls| uses(work, &job, rolls))?;
                let planned = plan_jewellery(work, &job, skills);
                can_be_made(work, &job, &used, &planned, rolls)?;
                Ok((job, rolls, used, planned))
            })
            .map_err(JewelOrderRefused::Work)?;
        checked.histories = checked.with_work(|work| row_histories(work, skills));
        checked.job = job;
        checked.rolls = rolls;
        checked.uses = used;
        checked.planned = planned;
        Ok(checked)
    }
}
