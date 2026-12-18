//! A hireling cooking the recipe its owner showed it: each run the recipe
//! is filled from what it carries (`Inventory::order_for_recipe`), checked
//! at the kitchen it stands at as a player's Cook is (`cook_kitchen.rs`:
//! the hearth sent to, a town's, a campfire it faces; cold away at the inn)
//! and run by the same rules (`connections::cook_run`). What it makes goes
//! into its pack, the rest to its owner's receive box; its sub-skills are
//! practised and the dish remembered in its own recipe book.

use shared::companion::{Task, Worked};
use shared::cooking::{Checked, CookOrder, CookingSkills, Ingredients, RecipeFill, run_ticks};
use shared::facing::Heading;
use shared::spot::Spot;

use super::hands::HirelingHands;
use super::run::{Begun, Place};
use crate::ServerWorld;
use crate::connections::Client;
use crate::connections::cook_run::cook_kitchen::{KitchenHere, Stand, kitchen_here};
use crate::connections::cook_run::{CookRan, check_cook, cook_run};
use crate::connections::hand_to_receive_box;

/// Hireling `i`'s next run worked out: its hands, the order, kitchen and
/// what it makes.
fn prepare(
    client: &Client,
    world: &mut ServerWorld,
    i: usize,
    place: Place,
) -> Option<(HirelingHands, CookOrder, KitchenHere, Checked)> {
    let job = client.companions.kept[i].work.as_ref()?;
    let Task::Cook {
        recipe, culture, ..
    } = &job.work.task
    else {
        return None;
    };
    let who = client.companions.kept[i].save.companion.id;
    let (visit, spot, heading) = match place {
        Place::Here(level) => {
            let (spot, heading, _) = world.at_work(level, who)?;
            (client.visit.as_ref(), spot, heading)
        }
        Place::Away => (None, Spot::default(), Heading::default()),
    };
    let stand = Stand {
        visit,
        spot,
        heading,
        world_position: client.world_position(),
    };
    let bench = job.work.at;
    // Only the hearth asked for matters to finding the kitchen.
    let asked = CookOrder {
        bench,
        rows: recipe.rows,
        sources: Vec::new(),
        steps: Vec::new(),
        culture: None,
        count: 1,
    };
    let here = kitchen_here(stand, world, &asked).ok()?;
    let hands = HirelingHands::of(client, world, i)?;
    let fill = RecipeFill {
        kitchen: here.kitchen(),
        bench,
        count: 1,
        culture: *culture,
    };
    let order = hands
        .gear
        .order_for_recipe(recipe, fill, Ingredients::built_in())?;
    let checked = check_cook(&hands, &order, &here)?;
    Some((hands, order, here, checked))
}

/// The next run's time, if it can be cooked now.
pub(super) fn begin(
    client: &Client,
    world: &mut ServerWorld,
    i: usize,
    place: Place,
) -> Option<Begun> {
    let (hands, order, _, _) = prepare(client, world, i, place)?;
    let ticks = run_ticks(&order.steps, CookingSkills::of(&hands.skills));
    Some(Begun { ticks })
}

/// The run landed: cooked from what it carries now, or `None` if that
/// changed.
pub(super) fn land(
    client: &mut Client,
    world: &mut ServerWorld,
    i: usize,
    place: Place,
    tick: u64,
) -> Option<Worked> {
    let (mut hands, order, here, checked) = prepare(client, world, i, place)?;
    let CookRan { made, .. } = cook_run(&mut hands, world, (&order, &here, &checked), tick);
    let HirelingHands {
        gear,
        book,
        practised,
        spilled,
        ..
    } = hands;
    client.companions.kept[i].save.recipes = book;
    super::keep_worked(client, world, i, gear, &practised, tick);
    let _ = hand_to_receive_box(client, spilled);
    Some(Worked::Cooked(made))
}
