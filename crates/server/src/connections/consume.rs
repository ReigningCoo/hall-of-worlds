//! Eating (`ClientMessage::Consume`): the top one of food, a fruit, a
//! vegetable, a fungus or a herb carried, or lying in reach, is taken and eaten
//! (`Sheet::eat`, a fruit: `eat_fruit.rs`, a vegetable: `eat_vegetable.rs`, a
//! fungus: `eat_fungus.rs`, a Dish's serving: `eat_dish.rs`, or a herb raw:
//! `eat_herb.rs`), in turn with the player's steps. Ointment is rubbed on
//! the same way (`rub_ointment.rs`), a potion drunk (`drink.rs`), and a drink
//! from a vessel, which stays, or a bottle, given back empty
//! (`drink_vessel.rs`).

use bevy::prelude::*;
use shared::bonus::{may_use_on_self, usable_on_self};
use shared::durability::freshened;
use shared::energy::handling_cost;
use shared::id::Id;
use shared::item::Item;
use shared::potion::POTION_GRAMS;
use shared::protocol::Busy;

use super::Client;
use super::eat_fruit::servings_fit;
use super::strength_room::eating_allowed;
use crate::ServerWorld;
use crate::ids::new_id;

/// Eats one of `item`, carried or on the ground. Whether the client is still
/// there, and what it cost (handling it), nothing if it was refused.
pub(super) fn consume(client: &mut Client, world: &mut ServerWorld, item: Id) -> (bool, u32) {
    let taken = match client.inventory.find(item) {
        Some(found) => Some(found.top().clone()),
        None => crate::ground::food_lying(client, world, item),
    };
    let inns = taken.is_some_and(|item| item.makes_inns());
    let before = client.sheet.before_taking();
    let done = take_in(client, world, item);
    // What The Way Inn's own does ends on leaving it (`sites::inn`).
    let (kind, now) = (client.inventory.creature, world.action_clock.ticks());
    client.sheet.note_taken(&before, inns, kind, now);
    done
}

/// `consume` itself.
fn take_in(client: &mut Client, world: &mut ServerWorld, item: Id) -> (bool, u32) {
    if let Some((told, cost)) = super::drink_vessel::drink_vessel(client, world, item) {
        return (told && seen_at(client, Busy::Drink, cost), cost);
    }
    let drinking = client
        .inventory
        .find(item)
        .is_some_and(|found| found.top().is_potion() || found.top().is_drinkable_bottle());
    let (told, cost) = eat(client, world, item);
    let busy = if drinking { Busy::Drink } else { Busy::Eat };
    (told && seen_at(client, busy, cost), cost)
}

impl Client {
    /// Leaving The Way Inn at `now`, its things just taken from them: what its
    /// food and drink did to them ends (`Sheet::leave_inns_effects`), and what
    /// they weigh and wear now counts. `false` if they have gone.
    pub(crate) fn end_inns_effects(&mut self, now: u64) -> bool {
        self.keep_worn(now);
        let kind = self.inventory.creature;
        let (sheet, situation) = self.sheet_and_situation();
        sheet.leave_inns_effects(kind, situation, now);
        self.refresh_attributes(now);
        self.update_speed(now);
        self.send_sheet(now) && self.send_vitals(now)
    }
}

/// Tells the player and onlookers they eat or drink, if it cost anything
/// (it wasn't refused): whether the client is still there.
fn seen_at(client: &mut Client, busy: Busy, cost: u32) -> bool {
    let ticks = crate::combat::ticks_for(cost, client.speed) as u32;
    cost == 0 || client.tell_busy(busy, ticks)
}

/// Eats (or drinks) one of `item`, carried or on the ground.
fn eat(client: &mut Client, world: &mut ServerWorld, item: Id) -> (bool, u32) {
    let tick = world.action_clock.ticks();
    let carried = client.inventory.find(item).is_some();
    let food = match carried {
        true => client.inventory.find(item).map(|found| found.top().clone()),
        false => crate::ground::food_lying(client, world, item),
    };
    if let Some(potion) = food.as_ref().filter(|food| food.is_potion())
        && !super::drink::may_drink(client, potion, tick)
    {
        return (client.send_sheet(tick) && client.send_inventory(), 0);
    }
    let allowed = food
        .as_ref()
        .is_none_or(|food| eating_allowed(client, world, (item, food), tick));
    let room = !carried
        || food
            .as_ref()
            .is_none_or(|food| servings_fit(client, world, item, food));
    let taken = match (allowed && room, carried) {
        (false, _) if !room => Err("its servings have nowhere to go"),
        (false, _) => Err("its Strength is needed"),
        (true, true) => take_carried(client, item),
        (true, false) => crate::ground::take_food(client, world, item),
    };
    let cost = match taken {
        Ok(eaten) if eaten.herb().is_some() => {
            super::eat_herb::eat_herb(client, world, &eaten, tick);
            handling_cost(eaten.total_weight())
        }
        Ok(eaten) if eaten.fruit().is_some() => {
            super::eat_fruit::eat_fruit(client, world, (&eaten, carried), tick);
            handling_cost(eaten.total_weight())
        }
        Ok(drunk) if drunk.is_potion() => {
            super::drink::drink(client, world, drunk, tick);
            handling_cost(POTION_GRAMS)
        }
        Ok(drunk) if drunk.is_drinkable_bottle() => {
            super::drink_vessel::drink_bottle(client, world, drunk, tick);
            handling_cost(POTION_GRAMS)
        }
        Ok(used) if used.ointment().is_some() => {
            super::rub_ointment::rub_ointment(client, &used, tick);
            handling_cost(used.total_weight())
        }
        Ok(eaten) if eaten.fungus().is_some() => {
            super::eat_fungus::eat_fungus(client, world, (&eaten, carried), tick);
            handling_cost(eaten.total_weight())
        }
        Ok(eaten) if eaten.kind == shared::item::ItemKind::Dish => {
            super::eat_dish::eat_dish(client, &eaten, tick);
            handling_cost(eaten.total_weight())
        }
        Ok(eaten) if eaten.vegetable().is_some() => {
            super::eat_vegetable::eat_vegetable(client, world, (&eaten, carried), tick);
            handling_cost(eaten.total_weight())
        }
        Ok(eaten) => {
            let eater = client.inventory.creature;
            // As long as it is fresh (`durability::freshened`).
            let effects = shared::bonus::eating(eaten.kind, eater, tick);
            let effects = effects.map(|effects| freshened(effects, eaten.condition));
            let (sheet, situation) = client.sheet_and_situation();
            sheet.change_effects(situation, tick, |on| {
                for effect in effects.into_iter().flatten() {
                    on.add(effect);
                }
            });
            client.unsaved = true;
            client.refresh_attributes(tick);
            handling_cost(eaten.total_weight())
        }
        Err(why) => {
            warn!("Refused eating {item:?}: {why}");
            0
        }
    };
    client.update_speed(tick);
    client.ground_told.again |= !carried;
    let told = client.send_inventory() && client.send_sheet(tick) && client.send_vitals(tick);
    (told, cost)
}

/// Takes the top one of a carried stack of food or herbs, to be eaten.
fn take_carried(client: &mut Client, item: Id) -> Result<Item, &'static str> {
    let found = client.inventory.find(item).ok_or("it isn't carried")?;
    if !usable_on_self(found.top()) {
        return Err("it can't be eaten");
    }
    if !may_use_on_self(found.top(), client.inventory.creature) {
        return Err("it isn't for its kind");
    }
    if found.holds_quest_item() || client.inventory.is_worn(item) {
        return Err("it can't be eaten from there");
    }
    let taken = client.inventory.take_one(item, &mut new_id);
    taken.ok_or("it can't be taken from there")
}
