//! Something let go of on one of the player's companions (companions' home
//! plan PR 7), as on themselves: a hireling eats food, drinks a potion,
//! reads a recipe scroll into its own recipe book and learns a spell
//! scroll into its spellbook; a pet only eats, and only what it eats
//! (`tame::eats`). What eating gives it is the player's food's effects
//! (`eaten_effects`), laid on the mob. The server checks it all again.

use super::{CompanionKind, CompanionRefusal};
use crate::bonus::{Bonus, Effect, EndsOn, Source, Stat, food as food_of};
use crate::creature::CreatureKind;
use crate::durability::freshened;
use crate::item::{Item, ItemKind, Quality};
use crate::vitals::Vital;

/// How far from the player, in cells, a companion takes things (Claude's
/// choice: a step past training's reach, as handing over is easier).
pub const GIVE_REACH: i64 = 2;

/// What a companion does with something given to it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GivenUse {
    Eat,
    Drink,
    /// A recipe scroll, read into its recipe book.
    Read,
    /// A spell scroll, learnt into its spellbook.
    Learn,
}

/// What a companion of `kind`, a creature of `creature`, does with the top
/// one of `item`, or why it won't take it.
pub fn given_use(
    kind: CompanionKind,
    creature: CreatureKind,
    item: &Item,
) -> Result<GivenUse, CompanionRefusal> {
    let top = item.top();
    if kind == CompanionKind::Pet {
        // Only what it eats; herbs aren't food (Claude's choice).
        let eats = super::tame::eats(creature).kinds();
        let food = top.kind != ItemKind::Herb && eats.contains(&top.kind);
        return food
            .then_some(GivenUse::Eat)
            .ok_or(CompanionRefusal::WontEat);
    }
    let books = kind == CompanionKind::Hireling;
    if top.is_potion() {
        return Ok(GivenUse::Drink);
    }
    if top.recipe().is_some() || top.spell_scroll().is_some() {
        let learn = top.spell_scroll().is_some();
        return match (books, learn) {
            (false, _) => Err(CompanionRefusal::NotHireling),
            (true, true) => Ok(GivenUse::Learn),
            (true, false) => Ok(GivenUse::Read),
        };
    }
    match person_eats(top, creature) {
        true => Ok(GivenUse::Eat),
        false => Err(CompanionRefusal::WontEat),
    }
}

/// Whether a person eats it: fruit, vegetables, dishes, fungi that are no
/// poison, and food that suits its kind (never what would poison it).
fn person_eats(top: &Item, creature: CreatureKind) -> bool {
    match top.kind {
        ItemKind::Fruit | ItemKind::Vegetable | ItemKind::Dish => true,
        ItemKind::Fungus => (top.fungus())
            .and_then(|form| crate::fungus::Fungi::built_in().get(&form.fungus))
            .is_some_and(|def| def.poison.is_none()),
        kind => food_of(kind).is_some_and(|food| food.suits(creature)),
    }
}

/// The effects of a creature of `creature` eating one serving of `eaten` at
/// `now`, as a player's (fresh as it is): a fruit's, a vegetable's, a
/// fungus's, a dish's Well Fed, other food's healing; meat and eggs heal a
/// pet as raw meat heals an orc.
pub fn eaten_effects(eaten: &Item, creature: CreatureKind, now: u64) -> Vec<Effect> {
    let effects = match eaten.kind {
        ItemKind::Fruit => (eaten.fruit())
            .and_then(|form| crate::fruit::Fruits::built_in().get(&form.fruit))
            .map(|def| crate::fruit::eating(def, now)),
        ItemKind::Vegetable => (eaten.vegetable())
            .and_then(|form| crate::vegetable::Vegetables::built_in().get(&form.vegetable))
            .map(|def| crate::vegetable::eating(def, now)),
        ItemKind::Fungus => (eaten.fungus())
            .and_then(|form| crate::fungus::Fungi::built_in().get(&form.fungus))
            .map(|def| crate::fungus::eating(def, now, NO_EATER)),
        ItemKind::Dish => (eaten.food().filter(|form| form.rest.is_none())).map(|form| {
            let quality = eaten.quality.unwrap_or(Quality::Common);
            let ingredients = crate::cooking::Ingredients::built_in();
            vec![crate::food::eating(form, quality, now, ingredients)]
        }),
        ItemKind::Meat | ItemKind::Egg => Some(vec![meat(eaten.kind, now)]),
        kind => crate::bonus::eating(kind, creature, now),
    };
    freshened(effects.unwrap_or_default(), eaten.condition)
}

/// Fungi's eater, for what never poisons: no deadly drain to work out.
const NO_EATER: crate::fungus::Eater = crate::fungus::Eater {
    most_health: 0,
    easy: false,
};

/// Meat's or an egg's healing for a pet: raw meat's for an orc.
fn meat(kind: ItemKind, now: u64) -> Effect {
    let raw = food_of(ItemKind::RawMeat).expect("raw meat is food");
    Effect {
        source: Source::Eaten(kind),
        bonuses: vec![Bonus::flat(
            Stat::Restore(Vital::Health),
            raw.restore as i32,
        )],
        start: now,
        end: Some(now + raw.ticks),
        ends_on: EndsOn::NOTHING,
    }
}
