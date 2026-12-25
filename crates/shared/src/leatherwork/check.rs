//! An order checked against what is carried and where (leatherwork plan PR
//! 5): both sides use it, the server before each run and when it lands.

use super::{
    LeatherJob, LeatherStep, Leathershop, LeatherworkOrder, MakeRefused, Making, Product,
    part_uses, plan_making,
};
use crate::craft::{Draft, Planned, Quench, WorkHistory, first_roll, roll_id};
use crate::creature::CreatureKind;
use crate::id::Id;
use crate::item::{Inventory, Item, Quality};
use crate::skill::Skills;
use crate::tanning::{TanChecked, TanRefused, Tanning, plan_tanning, rotten};

/// Why an order can't be run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LeatherRefused {
    /// Steps given to tan, or none to make.
    Steps,
    /// A step's tool is nowhere to hand.
    NoTool(super::Tool),
    /// Something named isn't carried, or is named twice.
    NotCarried,
    /// Tanning away from a Tannery.
    NoTannery,
    /// The Vat holds as many of this player's hides as it may.
    VatFull,
    /// The water isn't a bottle of fresh water.
    Water,
    /// The finish isn't in a bottle.
    Finish,
    Tan(TanRefused),
    Make(MakeRefused),
}

/// A tanning checked.
#[derive(Clone, Debug)]
pub struct TanJobChecked {
    pub checked: TanChecked,
    /// The hide and what goes in with it, as carried now.
    pub hide: Item,
    pub agents: Vec<Item>,
    pub planned: Planned,
}

/// A making checked, owning what `Making` borrows.
#[derive(Clone, Debug)]
pub struct MakeChecked {
    pub product: &'static Product,
    pub draft: Draft,
    /// What it is rolled from (`craft::roll_id`): the same item weighed here,
    /// shown on the panel and made.
    pub rolls: Id,
    pub steps: Vec<LeatherStep>,
    /// The leather, thread and metal as carried now, in order.
    pub leather: Vec<Item>,
    pub thread: Option<Item>,
    pub metal: Vec<Item>,
    /// The bottle of water heated at the Last.
    pub water: Option<Id>,
    /// The finish and the bottle it comes from.
    pub finish: Option<(Quench, Id)>,
    pub bench: bool,
    /// Who works (`Making::wearer`).
    pub wearer: CreatureKind,
    pub planned: Planned,
}

impl MakeChecked {
    /// The making, for the rules.
    pub fn with_making<R>(&self, f: impl FnOnce(&Making) -> R) -> R {
        let leather: Vec<&Item> = self.leather.iter().collect();
        let metal: Vec<&Item> = self.metal.iter().collect();
        f(&Making {
            draft: &self.draft,
            steps: &self.steps,
            leather: &leather,
            thread: self.thread.as_ref(),
            metal: &metal,
            water: self.water.is_some(),
            finish: self.finish.as_ref().map(|(quench, _)| quench.clone()),
            bench: self.bench,
            wearer: self.wearer,
        })
    }
}

/// What one run of an order does.
#[derive(Clone, Debug)]
pub enum LeatherChecked {
    Tan(Box<TanJobChecked>),
    Make(Box<MakeChecked>),
}

impl Inventory {
    /// Each of `ids` carried, none twice nor among `taken`.
    fn leather_pieces(&self, ids: &[Id], taken: &[Id]) -> Result<Vec<Item>, LeatherRefused> {
        let mut found = Vec::new();
        for (at, &id) in ids.iter().enumerate() {
            let item = self.carried_piece(id).ok_or(LeatherRefused::NotCarried)?;
            if ids[..at].contains(&id) || taken.contains(&id) {
                return Err(LeatherRefused::NotCarried);
            }
            found.push(item.clone());
        }
        Ok(found)
    }

    /// Checks one run of `order` at `shop` for a leatherworker with
    /// `skills` (a hide rotten by its decay clock refused).
    pub fn check_leatherwork(
        &self,
        order: &LeatherworkOrder,
        shop: &Leathershop,
        skills: &Skills,
    ) -> Result<LeatherChecked, LeatherRefused> {
        let named = match &order.job {
            LeatherJob::Tan { agents, .. } => agents.len(),
            LeatherJob::Make { leather, metal, .. } => leather.len() + metal.len(),
        };
        if !crate::craft::order_fits(order.steps.len(), named) {
            return Err(LeatherRefused::NotCarried);
        }
        match &order.job {
            LeatherJob::Tan {
                hide,
                agents,
                parchment,
            } => {
                if !order.steps.is_empty() {
                    return Err(LeatherRefused::Steps);
                }
                if !shop.tannery {
                    return Err(LeatherRefused::NoTannery);
                }
                let [hide] = &self.leather_pieces(&[*hide], &[])?[..] else {
                    return Err(LeatherRefused::NotCarried);
                };
                let agents = self.leather_pieces(agents, &[hide.id])?;
                let refs: Vec<&Item> = agents.iter().collect();
                let tanning = Tanning {
                    hide,
                    agents: &refs,
                    parchment: *parchment,
                    rotten: rotten(hide),
                };
                let checked = tanning.check().map_err(LeatherRefused::Tan)?;
                if !shop.vat_room {
                    return Err(LeatherRefused::VatFull);
                }
                let planned = plan_tanning(checked.hide.quality, skills);
                Ok(LeatherChecked::Tan(Box::new(TanJobChecked {
                    checked,
                    hide: hide.clone(),
                    agents,
                    planned,
                })))
            }
            LeatherJob::Make {
                draft,
                leather,
                thread,
                metal,
                water,
                finish,
            } => {
                if order.steps.is_empty() {
                    return Err(LeatherRefused::Steps);
                }
                let mut steps = Vec::new();
                for &tool in &order.steps {
                    let step = self.leather_tool(tool, shop);
                    steps.push(step.ok_or(LeatherRefused::NoTool(tool))?);
                }
                let leather_items = self.leather_pieces(leather, &[])?;
                let mut named: Vec<Id> = leather.clone();
                let thread = match thread {
                    None => None,
                    Some(id) => {
                        let found = self.leather_pieces(&[*id], &named)?.pop();
                        named.push(*id);
                        found
                    }
                };
                let metal_items = self.leather_pieces(metal, &named)?;
                named.extend(metal);
                let mut bottle = |id: &Option<Id>| -> Result<Option<(Quench, Id)>, LeatherRefused> {
                    let Some(id) = *id else {
                        return Ok(None);
                    };
                    let item = self.leather_pieces(&[id], &named)?.pop();
                    named.push(id);
                    let quench = item.as_ref().and_then(Quench::of);
                    Ok(Some((quench.ok_or(LeatherRefused::Finish)?, id)))
                };
                let water = match bottle(water) {
                    Ok(None) => None,
                    Ok(Some((Quench::Water, id))) => Some(id),
                    Err(LeatherRefused::NotCarried) => return Err(LeatherRefused::NotCarried),
                    _ => return Err(LeatherRefused::Water),
                };
                let finish = bottle(finish)?;
                let checked = MakeChecked {
                    rolls: roll_id(&leather_items),
                    product: Product::of(draft.kind, draft.request.construction)
                        .ok_or(LeatherRefused::Make(MakeRefused::NotMade))?,
                    draft: *draft,
                    steps,
                    leather: leather_items,
                    thread,
                    metal: metal_items,
                    water,
                    finish,
                    bench: shop.at_bench(),
                    wearer: self.creature,
                    // Planned once the making is checked, below.
                    planned: Planned {
                        chance: 0,
                        history: WorkHistory::default(),
                        quality: Quality::Common,
                    },
                };
                let (product, rolls, planned) = checked
                    .with_making(|making| {
                        let product = making.check()?;
                        let (rolls, _) =
                            first_roll(checked.rolls, |rolls| part_uses(making, product, rolls))?;
                        Ok((product, rolls, plan_making(making, skills)))
                    })
                    .map_err(LeatherRefused::Make)?;
                Ok(LeatherChecked::Make(Box::new(MakeChecked {
                    product,
                    rolls,
                    planned,
                    ..checked
                })))
            }
        }
    }
}
