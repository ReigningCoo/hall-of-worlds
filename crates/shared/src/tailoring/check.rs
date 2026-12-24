//! An order checked against what is carried and where (tailoring plan PR
//! 5): both sides use it, the server before each run and when it lands.

use super::{
    MakeRefused, Making, Process, ProcessRefused, Processed, Product, TailorJob, TailorStep,
    TailorUses, TailoringOrder, Tailorshop, plan_making, plan_process, uses,
};
use crate::craft::{Draft, Planned, Quench, roll_id};
use crate::id::Id;
use crate::item::{Inventory, Item};
use crate::skill::Skills;

/// Why an order can't be run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TailorRefused {
    /// A step's tool is nowhere to hand.
    NoTool(super::Tool),
    /// Something named isn't carried, or is named twice.
    NotCarried,
    /// The water isn't a bottle of fresh water.
    Water,
    /// The potion isn't a bottle of a potion.
    Potion,
    Process(ProcessRefused),
    Make(MakeRefused),
}

/// A process checked: what it takes and gives.
#[derive(Clone, Debug)]
pub struct ProcessChecked {
    pub steps: Vec<TailorStep>,
    /// The pieces going in, the bottles of Dye and the water's bottle, as
    /// carried now.
    pub inputs: Vec<Item>,
    pub dyes: Vec<Item>,
    /// The stacks the Dye comes from and how many of each.
    pub dye_stacks: Vec<(Id, u32)>,
    pub water: Option<Id>,
    pub combed: bool,
    pub cloth: super::ClothAsk,
    pub heat: bool,
    pub bench: bool,
    pub loom: bool,
    pub wheel: bool,
    pub processed: Processed,
    pub planned: Planned,
}

/// A making checked, owning what `Making` borrows.
#[derive(Clone, Debug)]
pub struct MakeChecked {
    pub product: Product,
    pub draft: Draft,
    pub steps: Vec<TailorStep>,
    /// The cloth, thread and bottles of Dye as carried now, in order.
    pub cloth: Vec<Item>,
    pub thread: Option<Item>,
    /// Fur leather and a Gold Ingot for a design's fur lining and gold
    /// thread (PR 3b).
    pub fur: Option<Item>,
    pub gold: Option<Item>,
    pub dyes: Vec<Item>,
    /// The stacks the Dye comes from and how many of each.
    pub dye_stacks: Vec<(Id, u32)>,
    /// The potion and the bottle it comes from.
    pub potion: Option<(Quench, Id)>,
    pub heat: bool,
    pub bench: bool,
    /// What it is rolled from (`craft::roll_id`): the same item weighed here,
    /// shown on the panel and made.
    pub rolls: Id,
    /// What it takes.
    pub uses: TailorUses,
    pub planned: Planned,
}

impl MakeChecked {
    /// The making, for the rules.
    pub fn with_making<R>(&self, f: impl FnOnce(&Making) -> R) -> R {
        let cloth: Vec<&Item> = self.cloth.iter().collect();
        let dyes: Vec<&Item> = self.dyes.iter().collect();
        f(&Making {
            draft: &self.draft,
            steps: &self.steps,
            cloth: &cloth,
            thread: self.thread.as_ref(),
            fur: self.fur.as_ref(),
            gold: self.gold.as_ref(),
            dyes: &dyes,
            potion: self.potion.as_ref().map(|(quench, _)| quench.clone()),
            heat: self.heat,
            bench: self.bench,
        })
    }
}

/// Bottles of Dye, one item each, and how many come from each stack.
type DyeTaken = (Vec<Item>, Vec<(Id, u32)>);

/// What one run of an order does.
#[derive(Clone, Debug)]
pub enum TailorChecked {
    Process(Box<ProcessChecked>),
    Make(Box<MakeChecked>),
}

impl TailorChecked {
    /// The row's steps, as found.
    pub fn steps(&self) -> &[TailorStep] {
        match self {
            Self::Process(checked) => &checked.steps,
            Self::Make(checked) => &checked.steps,
        }
    }
}

impl TailorChecked {
    /// The bottles of Dye it takes, and how many from each stack.
    pub fn dye_stacks(&self) -> &[(Id, u32)] {
        match self {
            Self::Process(checked) => &checked.dye_stacks,
            Self::Make(checked) => &checked.dye_stacks,
        }
    }
}

impl Inventory {
    /// Each of `ids` carried, none twice.
    fn tailor_pieces(&self, ids: &[Id]) -> Result<Vec<Item>, TailorRefused> {
        ids.iter()
            .map(|&id| self.carried_piece(id).cloned())
            .collect::<Option<Vec<Item>>>()
            .ok_or(TailorRefused::NotCarried)
    }

    /// So many bottles from each carried stack named, or all it has left,
    /// one item each, and how many from each.
    fn tailor_bottles(&self, stacks: &[(Id, u32)]) -> Result<DyeTaken, TailorRefused> {
        let (mut bottles, mut taken) = (Vec::new(), Vec::new());
        for &(id, count) in stacks {
            let stack = self.carried_piece(id).ok_or(TailorRefused::NotCarried)?;
            let count = count.min(stack.count());
            if count == 0 {
                return Err(TailorRefused::NotCarried);
            }
            taken.push((id, count));
            let mut one = stack.top().clone();
            one.above.clear();
            bottles.extend(std::iter::repeat_n(one, count as usize));
        }
        Ok((bottles, taken))
    }

    /// A carried bottle named, as a quench (water or a potion); `wrong` if
    /// it holds neither.
    fn tailor_bottle(
        &self,
        id: Option<Id>,
        wrong: TailorRefused,
    ) -> Result<Option<(Quench, Id)>, TailorRefused> {
        let Some(id) = id else {
            return Ok(None);
        };
        let bottle = self.carried_piece(id).ok_or(TailorRefused::NotCarried)?;
        Ok(Some((Quench::of(bottle).ok_or(wrong)?, id)))
    }

    /// Checks one run of `order` at `shop` for a tailor with `skills`, with
    /// every bottle of Dye it names (`check_tailoring` trims them).
    pub(super) fn check_tailoring_row(
        &self,
        order: &TailoringOrder,
        shop: &Tailorshop,
        skills: &Skills,
    ) -> Result<TailorChecked, TailorRefused> {
        let named = order.named();
        if !crate::craft::order_fits(order.steps.len(), named.len())
            || crate::craft::named_twice(&named)
        {
            return Err(TailorRefused::NotCarried);
        }
        let mut steps = Vec::new();
        for &tool in &order.steps {
            let step = self.tailor_tool(tool, shop);
            steps.push(step.ok_or(TailorRefused::NoTool(tool))?);
        }
        match &order.job {
            TailorJob::Process {
                inputs,
                combed,
                cloth,
                dyes,
                water,
            } => {
                let water = match self.tailor_bottle(*water, TailorRefused::Water)? {
                    None => None,
                    Some((Quench::Water, id)) => Some(id),
                    Some(_) => return Err(TailorRefused::Water),
                };
                let input_items = self.tailor_pieces(inputs)?;
                let (dye_items, dye_stacks) = self.tailor_bottles(dyes)?;
                let input_refs: Vec<&Item> = input_items.iter().collect();
                let dye_refs: Vec<&Item> = dye_items.iter().collect();
                let process = Process {
                    steps: &steps,
                    inputs: &input_refs,
                    combed: *combed,
                    cloth: *cloth,
                    dyes: &dye_refs,
                    water: water.is_some(),
                    heat: shop.heat,
                    bench: shop.at_bench(),
                    loom: shop.loom(),
                    wheel: shop.wheel(),
                };
                let processed = process.check(skills).map_err(TailorRefused::Process)?;
                let planned = plan_process(&process, &processed, skills);
                let checked = ProcessChecked {
                    inputs: input_items.clone(),
                    dyes: dye_items.clone(),
                    dye_stacks,
                    water,
                    combed: *combed,
                    cloth: *cloth,
                    heat: shop.heat,
                    bench: shop.at_bench(),
                    loom: shop.loom(),
                    wheel: shop.wheel(),
                    processed,
                    planned,
                    steps,
                };
                Ok(TailorChecked::Process(Box::new(checked)))
            }
            TailorJob::Make {
                draft,
                cloth,
                thread,
                fur,
                gold,
                dyes,
                potion,
            } => {
                let potion = match self.tailor_bottle(*potion, TailorRefused::Potion)? {
                    None => None,
                    Some((quench @ Quench::Potion(_), id)) => Some((quench, id)),
                    Some(_) => return Err(TailorRefused::Potion),
                };
                let one = |id: &Option<Id>| match id {
                    Some(id) => self.tailor_pieces(&[*id]).map(|mut found| found.pop()),
                    None => Ok(None),
                };
                let (thread, fur, gold) = (one(thread)?, one(fur)?, one(gold)?);
                let cloth = self.tailor_pieces(cloth)?;
                let (dyes, dye_stacks) = self.tailor_bottles(dyes)?;
                let mut checked = MakeChecked {
                    product: Product::of(draft.kind, draft.request.construction)
                        .ok_or(TailorRefused::Make(MakeRefused::NotMade))?,
                    draft: *draft,
                    steps,
                    rolls: roll_id(&cloth),
                    cloth,
                    thread,
                    fur,
                    gold,
                    dyes,
                    dye_stacks,
                    potion,
                    heat: shop.heat,
                    bench: shop.at_bench(),
                    uses: TailorUses {
                        cloth: Vec::new(),
                        offcuts: 0,
                        thread: 0,
                        dye_ml: 0,
                        layers: None,
                        fur: 0,
                        gold: 0,
                    },
                    planned: unplanned(),
                };
                let (product, used, planned) = checked
                    .with_making(|making| {
                        let product = making.check()?;
                        let used = uses(making, &product, checked.rolls, skills)?;
                        Ok((product, used, plan_making(making, skills)))
                    })
                    .map_err(TailorRefused::Make)?;
                checked.product = product;
                checked.uses = used;
                checked.planned = planned;
                Ok(TailorChecked::Make(Box::new(checked)))
            }
        }
    }
}

/// A plan to fill in once the rules have checked.
fn unplanned() -> Planned {
    Planned {
        chance: 0,
        history: Default::default(),
        quality: crate::item::Quality::Common,
    }
}
