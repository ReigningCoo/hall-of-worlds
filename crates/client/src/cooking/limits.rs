//! What the Cooking panel's spaces take (crafting panels plan PR 4): a
//! step's boxes any carried raw food with culinary data (at most
//! `MOST_FOODS` kinds; butchered ones by weight) or bottle, vessel or cask of water, milk or honey (at
//! most `MOST_LIQUIDS`); a row's source an intermediate, carried or in the
//! hearth's storage; the culture a Yeast item. A stack already in a step
//! dropped on it again gives one more (or 100 ml, or a cut's worth, more) where it is. Each
//! refusal says why, for the space's tip. Putting in, and swapping boxes.

use shared::cooking::Ingredients;
use shared::id::Id;
use shared::item::{Inventory, Item, ItemKind};
use shared::potion::Liquid;
use shared::pour::Held;

use super::bench::{Bench, Kind, Station};
use super::kitchen::KitchenNow;
use super::spaces::{MOST_FOODS, MOST_LIQUIDS, Place, most_put, one_drop};
use crate::craft_panel::{Input, Refusal, swap};

/// What `item` counts as in a step's box, if anything: water, milk or
/// honey as a liquid, a raw food with culinary data as a food, one that is a
/// butchered piece by weight.
pub(super) fn kind_of(item: &Item) -> Option<Kind> {
    let ingredients = Ingredients::built_in();
    if let Some(liquid) = Held::of(item).and_then(|held| held.liquid) {
        let ok = matches!(liquid, Liquid::Water(w) if !w.is_dirty())
            || ingredients.of_liquid(&liquid).is_some();
        return ok.then_some(Kind::Liquid);
    }
    ingredients.of_item(item)?;
    Some(match item.butchered() {
        Some(_) => Kind::Weighed,
        None => Kind::Food,
    })
}

/// How many foods, however counted, and how many liquids are in a step.
fn counts(station: &Station) -> (usize, usize) {
    let count = |kind: Kind| station.inputs.of(kind).count();
    (
        count(Kind::Food) + count(Kind::Weighed),
        count(Kind::Liquid),
    )
}

/// Whether a step's boxes keep to their limits, or the first broken.
pub(super) fn station_ok(station: &Station) -> Result<(), Refusal> {
    let (foods, liquids) = counts(station);
    if foods > MOST_FOODS {
        return Err("A step takes at most 6 foods");
    }
    if liquids > MOST_LIQUIDS {
        return Err("A step takes at most 3 liquids");
    }
    Ok(())
}

/// Whether a step has room for one more food or liquid.
pub(super) fn has_room(station: &Station) -> bool {
    let (foods, liquids) = counts(station);
    foods < MOST_FOODS || liquids < MOST_LIQUIDS
}

/// The carried stack `id`, if carried and not worn.
fn carried_stack(carried: &Inventory, id: Id) -> Result<&Item, Refusal> {
    if carried.is_worn(id) {
        return Err("Take it off first");
    }
    carried.find(id).ok_or("Not carried")
}

/// What the stack `id` dropped on a space would do: `Some` what a box
/// then holds (and which box: one more where the step has it already),
/// `None` for the source or culture taking it, or why it can't.
pub(super) fn fits(
    (bench, carried, kitchen): (&Bench, &Inventory, &KitchenNow),
    place: Place,
    id: Id,
) -> Result<Option<(usize, Input<Kind>)>, Refusal> {
    let (step, n) = match place {
        Place::Input(step, n) => (step, n),
        Place::Source(_) => {
            let item = (carried_stack(carried, id).ok().map(Item::top)).or(kitchen.stored(id));
            return match item.is_some_and(|item| item.kind == ItemKind::Intermediate) {
                true => Ok(None),
                false => Err("Only dough, stock, butter or another intermediate"),
            };
        }
        Place::Culture => {
            return match carried_stack(carried, id)?.top().yeast() {
                Some(_) => Ok(None),
                None => Err("Only a culture: yeast, yoghurt or koji"),
            };
        }
        Place::Faced(_) | Place::Ghost(..) => return Err("Not here"),
    };
    let top = carried_stack(carried, id)?.top();
    let kind = kind_of(top).ok_or("Only a raw food, or water, milk or honey")?;
    let station = bench.steps.get(step).ok_or("No such step")?;
    let (more, most) = (one_drop(kind, top), most_put(kind, carried, id));
    if let Some(at) = station.inputs.find(id) {
        let had = station.inputs.get(at).map_or(0, |input| input.amount);
        let amount = (had + more).min(most).max(had);
        return Ok(Some((at, Input { id, amount, kind })));
    }
    if most == 0 {
        return Err("There is none left in it");
    }
    let input = Input {
        id,
        amount: more.min(most),
        kind,
    };
    let mut after = station.clone();
    after.inputs.set(n, Some(input));
    station_ok(&after)?;
    Ok(Some((n, input)))
}

/// Puts the stack `id` in a space if it fits, or empties it with `None`.
pub(super) fn put(
    bench: &mut Bench,
    (carried, kitchen): (&Inventory, &KitchenNow),
    place: Place,
    id: Option<Id>,
) {
    let fitted = match id {
        Some(id) => match fits((bench, carried, kitchen), place, id) {
            Ok(fitted) => Some(fitted),
            Err(_) => return,
        },
        None => None,
    };
    bench.made = None;
    match place {
        Place::Source(row) => {
            if let Some(source) = bench.sources.get_mut(usize::from(row)) {
                *source = id;
            }
        }
        Place::Culture => bench.culture = id,
        Place::Faced(step) if id.is_none() => {
            if let Some(station) = bench.steps.get_mut(step) {
                station.faced = 0;
            }
        }
        Place::Input(step, n) => {
            let Some(station) = bench.steps.get_mut(step) else {
                return;
            };
            match fitted.flatten() {
                Some((at, input)) => station.inputs.set(at, Some(input)),
                None => station.inputs.set(n, None),
            }
        }
        Place::Faced(_) | Place::Ghost(..) => {}
    }
}

/// What dragging box `from` onto box `to` would do: what each holds after
/// they swap, or why not (a stack goes into a step holding it already only
/// by dropping it from the inventory, as one more).
pub(super) fn swap_fits(
    bench: &Bench,
    (from, to): ((usize, usize), (usize, usize)),
) -> Result<(Input<Kind>, Option<Input<Kind>>), Refusal> {
    let station = |step: usize| bench.steps.get(step).ok_or("No such step");
    let moved = station(from.0)?.inputs.get(from.1).ok_or("Nothing there")?;
    let back = station(to.0)?.inputs.get(to.1);
    // Elsewhere in the step it goes to, not in the box it replaces.
    let elsewhere = |(step, n): (usize, usize), id: Id| {
        let at = bench.steps.get(step).and_then(|s| s.inputs.find(id));
        at.is_some_and(|at| at != n)
    };
    if from.0 != to.0
        && (elsewhere(to, moved.id) || back.is_some_and(|back| elsewhere(from, back.id)))
    {
        return Err("That step has it already");
    }
    let mut steps = bench.steps.clone();
    swap(&mut steps, |s| &mut s.inputs, (from, to), (moved, back));
    station_ok(&steps[from.0])?;
    station_ok(&steps[to.0])?;
    Ok((moved, back))
}

/// Swaps two boxes if they may be (`swap_fits`).
pub(super) fn swap_boxes(bench: &mut Bench, (from, to): ((usize, usize), (usize, usize))) {
    if let Ok(contents) = swap_fits(bench, (from, to)) {
        swap(&mut bench.steps, |s| &mut s.inputs, (from, to), contents);
        bench.made = None;
    }
}
