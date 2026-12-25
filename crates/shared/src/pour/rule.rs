//! The Pour rule: what pouring one container into another does, or why not.

use serde::{Deserialize, Serialize};

use super::held::{BOTTLE_ML, Held, holding};
use crate::energy::handling_cost;
use crate::item::{Item, ItemKind};
use crate::item_form::ItemForm;
use crate::juice::{Mixed, mix};
use crate::potion::Liquid;

/// Why something can't be poured.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum PourRefused {
    /// One of them isn't a cask, a vessel or a bottle.
    NotContainers,
    /// Into itself.
    Itself,
    /// Nothing is in it.
    Empty,
    /// Potions stay in their bottles.
    Potion,
    /// The other holds something else: never two liquids together.
    Different,
    /// The other has no room (a bottle is only ever emptied whole).
    Full,
    /// Drawing from a cask needs a tap carried.
    NeedsTap,
    /// A bottle is only ever filled whole: there isn't a bottle's worth.
    TooLittle,
    /// Cordial takes at least as much juice as water.
    TooWatery,
    /// A cask still fermenting is left sealed.
    Fermenting,
    // New refusals go at the end: messages carry one by its place in this list.
}

impl PourRefused {
    /// Why, in a few words, for logs and the red line under the clothes.
    pub fn words(self) -> &'static str {
        match self {
            Self::NotContainers => "Only casks, vessels and bottles can be poured.",
            Self::Itself => "That is the same one.",
            Self::Empty => "There is nothing in it to pour.",
            Self::Potion => "Potions and ink stay in their bottles.",
            Self::Different => "It holds something else.",
            Self::Full => "There is no room for it.",
            Self::NeedsTap => "Drawing from a cask needs a tap.",
            Self::TooLittle => "There isn't enough to fill a bottle.",
            Self::TooWatery => "A cordial needs at least as much juice as water.",
            Self::Fermenting => "It is still fermenting.",
        }
    }
}

/// Both containers after pouring, and how many millilitres went.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Poured {
    pub from: Item,
    pub into: Item,
    pub ml: u32,
}

/// Pours `from` into `into` (one each, not stacks): as much as there is, up
/// to what `into` takes. Juice and water make cordial (`juice::mix`): water
/// poured into juice goes in only up to the juice's amount, and juice poured
/// into water must be at least as much as the water. `tap`: whether the one pouring carries a tap, which
/// drawing from a cask needs. `into` is sealed (if it can be) when it was
/// empty and filled from a cask; everything poured from or into opens.
pub fn pour(from: &Item, into: &Item, tap: bool) -> Result<Poured, PourRefused> {
    let (Some(source), Some(target)) = (Held::of(from), Held::of(into)) else {
        return Err(PourRefused::NotContainers);
    };
    if from.id == into.id {
        return Err(PourRefused::Itself);
    }
    let Some(liquid) = source.liquid else {
        return Err(PourRefused::Empty);
    };
    // Potions stay in their bottles, and so does Ink (counted in scrolls).
    if matches!(liquid, Liquid::Potion(_) | Liquid::Ink(_)) {
        return Err(PourRefused::Potion);
    }
    if [from, into].iter().any(|item| fermenting(item)) {
        return Err(PourRefused::Fermenting);
    }
    let from_cask = from.kind == ItemKind::Cask;
    let mut ml = source.ml.min(target.room);
    let mut made = liquid.clone();
    if let Some(held) = target.liquid.as_ref().filter(|held| **held != liquid) {
        match mix(&liquid, held) {
            // No more water than the juice already there.
            Some(Mixed::WaterIntoJuice(cordial)) => {
                ml = ml.min(target.ml);
                made = cordial;
            }
            Some(Mixed::JuiceIntoWater(_)) if ml < target.ml => {
                return Err(PourRefused::TooWatery);
            }
            Some(Mixed::JuiceIntoWater(cordial)) => made = cordial,
            // Vinegar added to a drink speeds its turning (drinks decision 13),
            // and enough of it makes the drink poorer, then vinegar.
            None => match (&liquid, held) {
                (Liquid::Vinegar(_), Liquid::Drink(drink)) => {
                    made = (**drink).clone().with_vinegar(target.ml, ml);
                }
                // Dyes blend their colours by the millilitre (owner, 2026-12-01).
                (Liquid::Dye(poured), Liquid::Dye(there)) => {
                    made = Liquid::Dye(there.blend(target.ml, *poured, ml));
                }
                _ => return Err(PourRefused::Different),
            },
        }
    }
    if from_cask && !tap {
        return Err(PourRefused::NeedsTap);
    }
    if ml == 0 || (from.kind == ItemKind::Bottle && ml < source.ml) {
        return Err(PourRefused::Full);
    }
    if into.kind == ItemKind::Bottle && ml < BOTTLE_ML {
        return Err(PourRefused::TooLittle);
    }
    let sealed = from_cask && target.ml == 0;
    let mut into_after = holding(into, &made, target.ml + ml, sealed);
    if from.kind == ItemKind::Bottle && into.kind == ItemKind::Bottle {
        // How good what is in it is goes with it, not the bottle's own.
        into_after.quality = from.quality;
    }
    // Any of the inn's in it makes it all the inn's (`item::OfInn`).
    into_after.inn.drink = from.inn.drink || (into.inn.drink && target.ml > 0);
    Ok(Poured {
        from: holding(from, &liquid, source.ml - ml, false).drink_mark_kept(),
        into: kept_clock(from, into, into_after),
        ml,
    })
}

/// Whether `item` is a cask still fermenting.
fn fermenting(item: &Item) -> bool {
    item.cask().is_some_and(|cask| cask.time.is_fermenting())
}

/// `after`, what `into` became, with the older opened clock of the two
/// (owner): how long a drink has been open goes with it from container to
/// container, so pouring never sets its turning back.
fn kept_clock(from: &Item, into: &Item, mut after: Item) -> Item {
    let older = opened_for(from).max(opened_for(into));
    match &mut after.form {
        Some(ItemForm::Cask(cask)) => cask.time.opened_for = older,
        Some(ItemForm::Vessel(vessel)) => vessel.glass.opened_for = older,
        Some(ItemForm::Bottle(bottle)) => bottle.glass.opened_for = older,
        _ => {}
    }
    after
}

/// How many seconds the drink in `item` has been open: none for what never
/// turns, such as water, or an empty one.
fn opened_for(item: &Item) -> u64 {
    let (liquid, secs) = match &item.form {
        Some(ItemForm::Cask(cask)) => (&cask.liquid, cask.time.opened_for),
        Some(ItemForm::Vessel(vessel)) => (&vessel.liquid, vessel.glass.opened_for),
        Some(ItemForm::Bottle(bottle)) => (&bottle.liquid, bottle.glass.opened_for),
        _ => return 0,
    };
    match liquid {
        Some(Liquid::Drink(_) | Liquid::Juice(_) | Liquid::Cordial(_)) => secs,
        _ => 0,
    }
}

/// What pouring this many millilitres costs: handling their weight, a gram
/// each.
pub fn pour_cost(ml: u32) -> u32 {
    handling_cost(ml)
}
