//! Something let go of on one of the client's own companions
//! (`CompanionAsk::Give`, companions' home plan PR 7): the top one of a
//! carried stack, the companion up and within `GIVE_REACH` on their level.
//! What it does with it is `shared::companion::fed::given_use`: eaten (its
//! effects on the mob, `Mob::eat_given`; a cut fruit's rest back to the
//! player), drunk (`Mob::drink_given`, the bottle back empty), a recipe
//! scroll read into a hireling's own recipe book, or a spell scroll learnt
//! into its spellbook if its Magic can cast it. Nothing moves on a refusal.

use shared::companion::CompanionRefusal;
use shared::companion::fed::{GIVE_REACH, GivenUse, eaten_effects, given_use};
use shared::id::Id;
use shared::item::{Item, Quality};
use shared::item_form::ItemForm;

use crate::ServerWorld;
use crate::connections::Client;
use crate::entities::Mob;
use crate::entities::companion::book_roles;
use crate::ids::new_id;
use crate::storage::CompanionSave;

/// Gives the top one of carried stack `item` to companion `who`: its id,
/// or why not.
pub(super) fn give(
    client: &mut Client,
    world: &mut ServerWorld,
    (who, item): (Id, Id),
) -> Result<Id, CompanionRefusal> {
    let save = (client.companions.kept.iter())
        .map(|kept| &kept.save)
        .find(|save| save.companion.id == who)
        .ok_or(CompanionRefusal::NotYours)?;
    let (kind, creature) = (save.companion.kind, save.creature);
    let top = given_item(client, item).ok_or(CompanionRefusal::WontEat)?;
    let used = given_use(kind, creature, &top)?;
    let tick = world.action_clock.ticks();
    let mob = mob_beside(client, world, who)?;
    match used {
        GivenUse::Eat => {
            let eaten = take(client, item)?;
            let eaten = cut(client, world, eaten);
            let mob = mob_beside(client, world, who)?;
            mob.eat_given(eaten_effects(&eaten, creature, tick), tick);
        }
        GivenUse::Drink => {
            let bottle = top.bottle().ok_or(CompanionRefusal::WontEat)?;
            let quality = top.quality.unwrap_or(Quality::Common);
            mob.drink_given(bottle.contents(), (quality, top.condition), tick)?;
            let mut empty = take(client, item)?;
            let bottle = empty.bottle().cloned().ok_or(CompanionRefusal::WontEat)?;
            empty.form = Some(ItemForm::Bottle(bottle.refilled(None)));
            empty.quality = None;
            crate::connections::give::give(client, world, empty);
        }
        GivenUse::Read => {
            let save = save_of(client, who)?;
            let mut book = save.recipes.clone();
            book.read(&top).map_err(|_| CompanionRefusal::KnowsRecipe)?;
            take(client, item)?;
            save_of(client, who)?.recipes = book;
        }
        GivenUse::Learn => learn(client, world, (who, item), &top)?,
    }
    client.unsaved = true;
    Ok(who)
}

/// Learns the spell on `scroll` into hireling `who`'s spellbook, if its
/// Magic can cast it, using the scroll up; its kit follows.
fn learn(
    client: &mut Client,
    world: &mut ServerWorld,
    (who, item): (Id, Id),
    scroll: &Item,
) -> Result<(), CompanionRefusal> {
    let spell =
        (scroll.spell_scroll().map(|form| form.spell.clone())).ok_or(CompanionRefusal::WontEat)?;
    let save = save_of(client, who)?;
    let sheet = save.skills.clone().ok_or(CompanionRefusal::CantCastYet)?;
    if shared::spell::check(&spell, Some(&sheet)).is_err() {
        return Err(CompanionRefusal::CantCastYet);
    }
    let mut book = (save.spellbook.clone()).unwrap_or_else(shared::spell::Spellbook::empty);
    book.learn(&spell).map_err(|why| match why {
        shared::spell_scroll::ScrollRefused::Full => CompanionRefusal::SpellbookFull,
        _ => CompanionRefusal::KnowsSpell,
    })?;
    take(client, item)?;
    let roles = book_roles(&book, &sheet, &world.populations.5);
    save_of(client, who)?.spellbook = Some(book.clone());
    mob_beside(client, world, who)?.learnt(book, roles);
    Ok(())
}

/// The top one of carried stack `item`, if it may be handed over: not worn,
/// no quest item.
fn given_item(client: &Client, item: Id) -> Option<Item> {
    let found = client.inventory.find(item)?;
    let held = found.holds_quest_item() || client.inventory.is_worn(item);
    (!held).then(|| found.top().clone())
}

/// Takes the top one of carried stack `item`.
fn take(client: &mut Client, item: Id) -> Result<Item, CompanionRefusal> {
    (client.inventory.take_one(item, &mut new_id)).ok_or(CompanionRefusal::WontEat)
}

/// One serving of `eaten`, the rest of it (a cut fruit, vegetable or
/// fungus) back with the player.
fn cut(client: &mut Client, world: &mut ServerWorld, eaten: Item) -> Item {
    let cut = (shared::fruit::cut(&eaten, &mut new_id))
        .or_else(|| shared::vegetable::cut(&eaten, &mut new_id))
        .or_else(|| shared::fungus::cut(&eaten, &mut new_id));
    let Some((serving, rest)) = cut else {
        return eaten;
    };
    if let Some(rest) = rest {
        crate::connections::eat_fruit::put_back(client, world, rest, true);
    }
    serving
}

/// The client's own companion `who`, as saved.
fn save_of(client: &mut Client, who: Id) -> Result<&mut CompanionSave, CompanionRefusal> {
    (client.companions.kept.iter_mut())
        .map(|kept| &mut kept.save)
        .find(|save| save.companion.id == who)
        .ok_or(CompanionRefusal::NotYours)
}

/// Companion `who` on the client's level, up and within `GIVE_REACH`.
fn mob_beside<'w>(
    client: &Client,
    world: &'w mut ServerWorld,
    who: Id,
) -> Result<&'w mut Mob, CompanionRefusal> {
    let visit = client.visit.as_ref().ok_or(CompanionRefusal::TooFar)?;
    let (x, y) = visit.position();
    let population =
        (world.populations.0.get_mut(&visit.population())).ok_or(CompanionRefusal::TooFar)?;
    let mob = (population.mobs.iter_mut())
        .find(|mob| mob.id == who)
        .ok_or(CompanionRefusal::TooFar)?;
    let near = (mob.position.0 - x).abs().max((mob.position.1 - y).abs()) <= GIVE_REACH;
    match (near, mob.knocked_out()) {
        (false, _) => Err(CompanionRefusal::TooFar),
        (true, true) => Err(CompanionRefusal::Unconscious),
        (true, false) => Ok(mob),
    }
}
