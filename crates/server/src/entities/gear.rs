//! What mobs wear and carry, giving them things, and killing them.

use shared::blade::limits_for_wielder;
use shared::creature::CreatureKind;
use shared::dungeon::line_is_clear;
use shared::id::Id;
use shared::item::{Inventory, ItemKind, MadeAt, Quality, StackLimits, coin_items};
use shared::item_form::{give_blade_within, give_blunt_within};
use shared::mob::{GIVE_REACH, Habitat, give_any_shield, give_mob_potion, suits_hands};
use shared::produce::{Source, suit_to_place};
use shared::protocol::CharacterId;
use shared::sheet::{Attributes, Sheet};

use super::cells_apart;
use crate::ServerWorld;
use crate::connections::Client;
use crate::ids::new_id;
use crate::storage::{MobRecord, SiteId};

/// How many times a weapon is made again for a kind whose hands want one
/// held another way (minotaurs, birdfolk) before it goes without.
const HAND_TRIES: usize = 12;

/// A new mob's belongings: it wears what it can, and keeps the rest in its
/// inventory while there is room, its money last as the fewest coins. Only what is
/// worn or a weapon (a blade or a blunt one) is made to its size; a shield is
/// its kind's, a bottle holds its potion. Armour is made to suit its `attributes`
/// where it can be (`suited`), and weapons as its hands take them. Its fruit
/// and vegetables are what it foraged on `land`.
pub(super) fn dressed(
    kind: CreatureKind,
    attributes: &Attributes,
    gear: &[(ItemKind, Option<Quality>)],
    coins: u64,
    made_at: MadeAt,
    land: &Habitat,
) -> Inventory {
    let mut carrying = Inventory {
        creature: kind,
        outfitted: true,
        size: kind.def().inventory,
        ..Inventory::default()
    };
    // A weapon beside a shield is one-handed (`suits_hands`).
    let shield = gear.iter().any(|&(item, _)| item == ItemKind::Shield);
    for &(item, quality) in gear {
        let quality = quality.unwrap_or_default();
        let Some(mut new) = (0..HAND_TRIES).find_map(|_| {
            let mut new = super::suited::suited(attributes, || {
                crate::connections::made_for(&carrying, item, None, false, quality, made_at)
            });
            // A weapon its kind's hands take (`shared::mob`'s `hands`).
            (fit_weapon(&mut new, &carrying) && suits_hands(kind, &new, shield)).then_some(new)
        }) else {
            continue;
        };
        // Its kind's shield (`shared::mob`'s `shield_gear`), else a plain
        // round one (a Guardian hireling's), not any.
        if item == ItemKind::Shield && !give_any_shield(&mut new, kind) {
            continue;
        }
        // Its potion (`shared::mob`'s `potion_gear`), not an empty bottle.
        if item == ItemKind::Bottle && !give_mob_potion(&mut new) {
            continue;
        }
        suit_to_place(&mut new, land, Source::Foraged);
        new.roll_secrets();
        // Clothes go straight on, as they may be bigger than its inventory.
        if carrying.check_wear_new(&new).is_ok() {
            let _ = carrying.wear_new(new);
        } else {
            // Their own things don't stack.
            let _ = carrying.give(new, StackLimits::NONE, &mut crate::ids::new_id);
        }
    }
    // Something to shoot with what it holds, and a weapon for hand to hand.
    super::archer::with_ammo(&mut carrying, made_at);
    super::archer::with_sidearm(&mut carrying, made_at);
    // Whole stacks, each put where it fits.
    let most = StackLimits::default().most;
    for coins in coin_items(coins, most, Some(made_at), &mut new_id) {
        let _ = carrying.give(coins, StackLimits::NONE, &mut crate::ids::new_id);
    }
    carrying
}

/// Makes `new`, if it is a weapon (a blade or a blunt one), one that
/// `carrying`'s creature can lift without being burdened and that suits its
/// size and fits its inventory: whether it could be (anything else always
/// can).
pub(super) fn fit_weapon(new: &mut shared::item::Item, carrying: &Inventory) -> bool {
    let kind = carrying.creature;
    let (blade, blunt) = (
        new.kind.blade_family().is_some(),
        new.kind.blunt_family().is_some(),
    );
    if !blade && !blunt {
        return true;
    }
    // Past half of what it can carry it is burdened: see `Sheet::load`. Its
    // kind's plain sheet is near enough for choosing what it carries.
    let lifting = Sheet::new(kind).capacity(kind.def().size) / 2;
    let spare = lifting.saturating_sub(carrying.total_weight());
    let mut limits = limits_for_wielder(kind.def().size, spare);
    let (width, height) = kind.def().inventory;
    let longest = limits.fits.map_or(u8::MAX, |(_, longest)| longest);
    limits.fits = Some((width.min(height), width.max(height).min(longest)));
    match blade {
        true => give_blade_within(new, &limits),
        false => give_blunt_within(new, &limits),
    }
}

/// A player gives a carried item to a mob near enough and in sight. It remembers,
/// and keeps the item. What kind of creature it was.
pub(crate) fn give(
    client: &mut Client,
    world: &mut ServerWorld,
    item: Id,
    to: Id,
) -> Result<CreatureKind, &'static str> {
    give_within(client, world, (item, to), GIVE_REACH)
}

/// As `give`, from up to `reach` cells away (a trade's reach).
pub(crate) fn give_within(
    client: &mut Client,
    world: &mut ServerWorld,
    (item, to): (Id, Id),
    reach: i64,
) -> Result<CreatureKind, &'static str> {
    let character = client.character_id.ok_or("nobody to remember")?;
    let visit = client.visit.as_mut().ok_or("not in a site")?;
    let (from, place) = (visit.position(), visit.population());
    let population = world
        .populations
        .0
        .get_mut(&place)
        .ok_or("nobody on this level")?;
    let mob = population
        .mobs
        .iter_mut()
        .find(|mob| mob.id == to)
        .ok_or("no such mob here")?;
    if cells_apart(from, mob.position) > reach
        || !line_is_clear(&population.level, from, mob.position)
    {
        return Err("too far away");
    }
    let item = client
        .inventory
        .hand_over(item)
        .ok_or("can't hand that over")?;
    mob.memory.remember_gift(character);
    let kind = mob.kind;
    let (home_level, home, memory) = (mob.home_level, mob.home, mob.memory.clone());
    let site = mob.kept_with(place.0);
    let record = record_of(world, site, (to, home_level, home));
    record.memory = memory;
    record.carried.push(item);
    Ok(kind)
}

/// What is kept of a mob (`id`, `home_level`, `home`) on `site`: saved with the
/// level it belongs on, wherever it has got to. In the wilderness its block is
/// marked, to be kept until it resets.
pub(super) fn record_of(
    world: &mut ServerWorld,
    site: SiteId,
    (id, home_level, home): (Id, u32, (i64, i64)),
) -> &mut MobRecord {
    if site == SiteId::Wilderness {
        super::wild::touched(world, home);
    }
    let saved = world.site_mut(site).levels.entry(home_level).or_default();
    saved.records.entry(id).or_default()
}

/// A mob in the player's sight dies (dev tools). All it had falls where it stood, and
/// it is gone for good: nothing of it is kept but that its spawn is dead.
pub(crate) fn kill(
    client: &mut Client,
    world: &mut ServerWorld,
    mob: Id,
) -> Result<(), &'static str> {
    let visit = client.visit.as_mut().ok_or("not in a site")?;
    let place = visit.population();
    // Where things fall: in the wilderness the area's number isn't a level.
    let here_index = visit.index();
    let population = world
        .populations
        .0
        .get_mut(&place)
        .ok_or("nobody on this level")?;
    let index = population
        .mobs
        .iter()
        .position(|one| one.id == mob)
        .ok_or("no such mob here")?;
    let at = population.mobs[index].position;
    if !visit.can_see(at.0, at.1) {
        return Err("out of sight");
    }
    // A companion is knocked out, never killed (`companion`).
    if population.mobs[index].companion().is_some() {
        let tick = world.action_clock.ticks();
        world.knock_out_companion(mob, tick);
        return Ok(());
    }
    bury(world, place, here_index, mob, true);
    Ok(())
}

/// A mob on this level (`place`, whose own level is `here_index`) has died: it
/// goes, never to be made again, and if it `leaves` anything (it wasn't
/// deleted by developer tools or eaten by hunters) what it had falls where it
/// stood, an animal leaves its corpse (`corpses::leave`) and its killers count
/// it.
pub(super) fn bury(
    world: &mut ServerWorld,
    place: (SiteId, u32),
    here_index: u32,
    mob: Id,
    leaves: bool,
) {
    let Some(population) = world.populations.0.get_mut(&place) else {
        return;
    };
    let Some(index) = population.mobs.iter().position(|one| one.id == mob) else {
        return;
    };
    let dead = population.mobs.remove(index);
    world.died.insert(mob);
    if leaves {
        let provoked = dead.harmed_by.credited(world.action_clock.ticks());
        let provoked = provoked.filter(|&who| dead.memory.provoked(&CharacterId(who)));
        world.kills.push(super::Kill {
            place,
            kind: dead.kind,
            by: dead.harmed_by.clone(),
            alignment: dead.alignment,
            provoked: provoked.collect(),
            boss: dead.is_boss(),
            hostile: dead.temper() == shared::creature::Temper::Hostile,
            escort: (dead.escort.as_ref()).map(|escort| (escort.quester, escort.quest)),
            home: dead.kept_with(place.0),
            band: dead.band,
        });
    }
    population.due.retain(|&(_, id)| id != mob);
    let record = forget_spawn(world, place, &dead);
    if !leaves {
        return;
    }
    let mut left = record.gear.map_or_else(Vec::new, Inventory::spilled);
    // Its own gear falls a little worn (owner: 90 to 100%), not what it was
    // given (durability plan PR 3).
    let mut rng = crate::combat::luck(world.action_clock.ticks(), mob, mob);
    for item in &mut left {
        item.as_loot(&mut rng);
    }
    left.extend(record.carried);
    // Its body lies where it fell, holding what it had (combat feedback
    // plan PR 6).
    crate::corpses::leave(world, (place.0, here_index), &dead, left);
}

/// A mob taken off level `place` for good (died, or tamed: `companion`): its
/// spawn is never made again, and what its site kept of it is let go of and
/// given back (what it carried and wore).
pub(super) fn forget_spawn(
    world: &mut ServerWorld,
    place: (SiteId, u32),
    gone: &super::Mob,
) -> MobRecord {
    // Its home level was waiting for it to come back.
    if !gone.way_back.is_empty()
        && let Some(home) = world.populations.0.get_mut(&(place.0, gone.home_level))
    {
        home.away = home.away.saturating_sub(1);
    }
    // A site's mob about in the wilderness is kept with its site.
    let kept_with = gone.kept_with(place.0);
    if kept_with == SiteId::Wilderness {
        super::wild::touched(world, gone.home);
    }
    // One fewer of its block's about, so the block isn't thought still full.
    if place.0 == SiteId::Wilderness && gone.is_kept() {
        world.wilderness.gone(gone.home);
    }
    // What it had is saved with the level it belongs on, wherever it has got to.
    // One not kept (developer tools', a quest's extras) is never marked dead.
    let kept = gone.is_kept();
    let site = world.site_mut(kept_with);
    let saved = site.levels.entry(gone.home_level).or_default();
    if kept {
        saved.dead.insert(gone.number);
    }
    saved.mobs.remove(&gone.number);
    saved.unsettled.remove(&gone.number);
    saved.records.remove(&gone.id).unwrap_or_default()
}
