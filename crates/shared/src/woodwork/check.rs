//! An order checked against what is carried and where (woodwork plan PR 3):
//! both sides use it, the server before each run and when it lands.

use super::{
    Gathered, MakeRefused, Making, ProcessRefused, Processing, Product, Tool, WoodStep,
    WoodworkOrder, Workshop, part_uses, plan_making, processing,
};
use crate::cask::Toast;
use crate::craft::{Draft, Planned, Quench, first_roll, roll_id, sub_root};
use crate::creature::CreatureKind;
use crate::id::Id;
use crate::item::{Inventory, Item};
use crate::skill::Skills;

/// Why an order can't be run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WoodRefused {
    /// No steps, or more than one to process with.
    Steps,
    /// A step's tool is nowhere to hand (the Lathe away from a Workbench).
    NoTool(Tool),
    /// Something named isn't carried nor lying in reach, or is named twice.
    NotCarried,
    /// The finish isn't oil or a potion.
    Finish,
    Process(ProcessRefused),
    Make(MakeRefused),
}

/// A processing step checked.
#[derive(Clone, Debug)]
pub struct ProcessChecked {
    pub processing: Processing,
    /// The log or piece as carried now.
    pub input: Item,
    pub step: WoodStep,
    /// The ∛ of its tool's sub-skill (the yield).
    pub root: u32,
}

/// A making checked, owning what `Making` borrows.
#[derive(Clone, Debug)]
pub struct MakeChecked {
    pub product: &'static Product,
    pub draft: Draft,
    /// What it is rolled from (`craft::roll_id`): the same item weighed here,
    /// shown on the panel and made.
    pub rolls: Id,
    pub steps: Vec<WoodStep>,
    /// The parts, in order: each as one piece of all its box has to draw on.
    pub parts: Vec<Item>,
    /// The pieces each part is made up of (`Gathered`).
    pub gathered: Vec<Gathered>,
    /// The metal parts as carried now, in order.
    pub metal: Vec<Item>,
    /// The finish and the bottle it comes from.
    pub finish: Option<(Quench, Id)>,
    pub toast: Toast,
    pub place: super::Place,
    pub today: u64,
    /// Who works (`Making::wearer`).
    pub wearer: CreatureKind,
    pub planned: Planned,
}

impl MakeChecked {
    /// The making, for the rules.
    pub fn with_making<R>(&self, f: impl FnOnce(&Making) -> R) -> R {
        let parts: Vec<&Item> = self.parts.iter().collect();
        let metal: Vec<&Item> = self.metal.iter().collect();
        f(&Making {
            draft: &self.draft,
            steps: &self.steps,
            parts: &parts,
            metal: &metal,
            finish: self.finish.as_ref().map(|(quench, _)| quench.clone()),
            toast: self.toast,
            place: self.place,
            today: self.today,
            wearer: self.wearer,
        })
    }
}

/// What one run of an order does.
#[derive(Clone, Debug)]
pub enum WoodChecked {
    Process(Box<ProcessChecked>),
    Make(Box<MakeChecked>),
}

impl Inventory {
    /// Checks one run of `order` at `shop` for a woodworker with `skills`.
    pub fn check_woodwork(
        &self,
        order: &WoodworkOrder,
        shop: &Workshop,
        skills: &Skills,
    ) -> Result<WoodChecked, WoodRefused> {
        let named = match &order.work {
            super::Work::Process { .. } => 1,
            super::Work::Make { parts, metal, .. } => parts.len() + metal.len(),
        };
        if order.steps.is_empty() || !crate::craft::order_fits(order.steps.len(), named) {
            return Err(WoodRefused::Steps);
        }
        let mut steps = Vec::new();
        for &tool in &order.steps {
            let (step, _) = self
                .woodwork_tool(tool, shop)
                .ok_or(WoodRefused::NoTool(tool))?;
            steps.push(step);
        }
        match &order.work {
            super::Work::Process { input, rive_into } => {
                let [step] = steps[..] else {
                    return Err(WoodRefused::Steps);
                };
                let input = self
                    .woodwork_piece(*input, shop)
                    .ok_or(WoodRefused::NotCarried)?;
                let processing =
                    processing(step.tool, input, *rive_into).map_err(WoodRefused::Process)?;
                Ok(WoodChecked::Process(Box::new(ProcessChecked {
                    processing,
                    input: input.clone(),
                    step,
                    root: sub_root(skills, step.tool.sub_skill()),
                })))
            }
            super::Work::Make {
                draft,
                parts,
                metal,
                finish,
                toast,
            } => {
                let mut held: Vec<Item> = Vec::new();
                for (at, &id) in parts.iter().enumerate() {
                    let part = self
                        .woodwork_piece(id, shop)
                        .ok_or(WoodRefused::NotCarried)?;
                    if parts[..at].contains(&id) {
                        return Err(WoodRefused::NotCarried);
                    }
                    held.push(part.clone());
                }
                let mut fitted: Vec<Item> = Vec::new();
                for (at, &id) in metal.iter().enumerate() {
                    let part = self.carried_piece(id).ok_or(WoodRefused::NotCarried)?;
                    if metal[..at].contains(&id) || parts.contains(&id) {
                        return Err(WoodRefused::NotCarried);
                    }
                    fitted.push(part.clone());
                }
                let finish = match finish {
                    None => None,
                    Some(id) => {
                        let bottle = self.carried_piece(*id).ok_or(WoodRefused::NotCarried)?;
                        Some((Quench::of(bottle).ok_or(WoodRefused::Finish)?, *id))
                    }
                };
                // Rolled from the pieces named, however many are used with them.
                let rolls = roll_id(&held);
                let metal_refs: Vec<&Item> = fitted.iter().collect();
                let from = |gathered: Vec<Gathered>| {
                    let parts: Vec<Item> = gathered.iter().map(Gathered::whole).collect();
                    let refs: Vec<&Item> = parts.iter().collect();
                    let making = Making {
                        draft,
                        steps: &steps,
                        parts: &refs,
                        metal: &metal_refs,
                        finish: finish.as_ref().map(|(quench, _)| quench.clone()),
                        toast: *toast,
                        place: shop.place(),
                        today: shop.today,
                        wearer: self.creature,
                    };
                    let product = making.check()?;
                    let (rolls, _) = first_roll(rolls, |rolls| part_uses(&making, product, rolls))?;
                    let planned = plan_making(&making, product, skills);
                    Ok((product, rolls, planned, parts, gathered))
                };
                let built = Product::for_making(draft.kind, !metal.is_empty())
                    .is_some_and(Product::built_of_pieces);
                let alone = match built {
                    true => None,
                    false => Some(from(held.iter().cloned().map(Gathered::one).collect())),
                };
                // Other things take more only when the pieces named are too
                // small by themselves.
                let (product, rolls, planned, held, gathered) = match alone {
                    None | Some(Err(MakeRefused::TooLittle(_))) => {
                        from(self.gather_wood(&held, shop))
                    }
                    Some(alone) => alone,
                }
                .map_err(WoodRefused::Make)?;
                let checked = MakeChecked {
                    product,
                    draft: *draft,
                    rolls,
                    steps,
                    parts: held,
                    gathered,
                    metal: fitted,
                    finish,
                    toast: *toast,
                    place: shop.place(),
                    today: shop.today,
                    wearer: self.creature,
                    planned,
                };
                Ok(WoodChecked::Make(Box::new(checked)))
            }
        }
    }
}
