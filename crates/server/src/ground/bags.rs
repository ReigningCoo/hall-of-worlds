//! Finding and changing the bags on a level's ground: by where they are in
//! units, within someone's reach (`shared::ground::in_reach`).

use shared::creature::Size;
use shared::ground::{in_reach, reach};
use shared::id::Id;
use shared::item::{Item, ItemKind};
use shared::spot::{CELL_SPAN, Spot};

use crate::ServerWorld;
use crate::connections::{Client, hand_to_receive_box};
use crate::storage::{LevelSave, SiteId};

/// The bags on a level's ground: where each is, and what is in it, oldest first.
type Bags = crate::storage::SpotMap<Vec<Item>>;

/// Where the player stands, in units, and which level's ground it is on:
/// in one of the inn's own rooms, their own copy's (`Visit::ground_site`).
pub(super) fn standing_at(client: &Client) -> Option<(SiteId, u32, Spot)> {
    let visit = client.visit.as_ref()?;
    Some((visit.ground_site(), visit.index(), visit.spot()))
}

/// The level the player is on, to change.
pub(super) fn level_mut<'a>(
    world: &'a mut ServerWorld,
    client: &Client,
) -> Option<&'a mut LevelSave> {
    let (id, index, _) = standing_at(client)?;
    Some(world.site_mut(id).levels.entry(index).or_default())
}

/// The bags someone of this size standing at `at` can reach, nearest first.
pub(super) fn bags_in_reach(bags: &Bags, size: Size, at: Spot) -> Vec<Spot> {
    let (x, y) = at.cell();
    let cells = (reach(size) / CELL_SPAN.unsigned_abs()) as i64 + 1;
    let across = 2 * cells + 1;
    let near = bags.within((x - cells, y - cells, across, across));
    let mut found: Vec<Spot> = (near.map(|(&bag, _)| bag))
        .filter(|&bag| in_reach(size, at, bag))
        .collect();
    found.sort_by_key(|&bag| (at.distance_squared(bag), bag));
    found
}

/// Puts these on the ground for someone of this size at `at`: into the nearest
/// bag in reach (not a shield standing alone), or a new one at their feet,
/// whose place is returned.
pub(crate) fn drop_at(
    bags: &mut Bags,
    size: Size,
    at: Spot,
    items: impl IntoIterator<Item = Item>,
) -> Option<Spot> {
    // Never into a shield standing on its own (shields plan PR 8).
    let nearest = (bags_in_reach(bags, size, at).into_iter())
        .find(|bag| !bags[bag].iter().any(|item| item.placed_heading().is_some()));
    let into = nearest.unwrap_or(at);
    lay_at(bags, into, items);
    nearest.is_none().then_some(into)
}

/// Puts these on the ground exactly at `at`, in the bag there or a new one:
/// a body's things lie under it (`corpses::leave`).
pub(crate) fn lay_at(bags: &mut Bags, at: Spot, items: impl IntoIterator<Item = Item>) {
    // Yeast, casks, resting food and decay on the ground go by real time
    // (`shared::yeast`, `shared::ferment`, `shared::food`, `shared::durability`).
    let now = crate::quests::unix_now().max(0) as u64;
    let items = items.into_iter().map(|mut item| {
        item.lay_yeast_down(now);
        item.lay_food_down(now);
        item.lay_decay_down(now);
        item.lay_casks_down(now);
        item
    });
    bags.entry(at).or_default().extend(items);
}

/// Puts this on the ground by the player, as the newest in its bag. A new pile
/// on the wilderness's ground gets the player an automatic map mark. On no
/// level (the world map, the Hall) there is no ground to put it on: it goes
/// into the player's receive box.
pub(crate) fn put_down(client: &mut Client, world: &mut ServerWorld, mut item: Item) {
    // Quest items are destroyed rather than left for anyone (owner): one on
    // its own, or any inside what is put down.
    if item.is_quest_item() {
        return;
    }
    item.strip_quest_items();
    let size = client.size();
    let logs = item.kind == ItemKind::Log;
    let Some((site, index, at)) = standing_at(client) else {
        hand_to_receive_box(client, vec![item]);
        return;
    };
    let level = world.site_mut(site).levels.entry(index).or_default();
    let started = drop_at(&mut level.ground, size, at, [item]);
    if let Some(pile) = started
        && site == SiteId::Wilderness
        && index == 0
    {
        client.mark_pile(pile, logs, world.width);
    }
}

impl ServerWorld {
    /// Where something left at `at` on a level of `site` lies: in the
    /// wilderness its place round the planet, as a mob or a shot may be past
    /// the seam, where nobody ever walks to.
    pub(crate) fn on_ground(&self, site: SiteId, at: Spot) -> Spot {
        if site != SiteId::Wilderness {
            return at;
        }
        let (x, _) = at.cell();
        let round = self.wilderness.wild.wrap(x);
        at.offset((round - x) * CELL_SPAN, 0)
    }
}

/// The bag in the player's reach this is in, nearest first.
fn holding(client: &Client, bags: &Bags, item: Id) -> Option<Spot> {
    let (.., at) = standing_at(client)?;
    let reachable = bags_in_reach(bags, client.size(), at);
    reachable
        .into_iter()
        .find(|bag| bags[bag].iter().any(|one| one.id == item))
}

/// The bag in the player's reach this is in, and all that is in it.
pub(super) fn bag_of<'a>(
    client: &Client,
    world: &'a ServerWorld,
    item: Id,
) -> Option<(Spot, &'a [Item])> {
    let (site, index, _) = standing_at(client)?;
    let bags = &world.sites.get(&site)?.levels.get(&index)?.ground;
    let bag = holding(client, bags, item)?;
    Some((bag, bags[&bag].as_slice()))
}

/// Takes this out of its bag in the player's reach. A bag left empty goes.
pub(super) fn take_up(client: &Client, world: &mut ServerWorld, item: Id) -> Option<Item> {
    let level = level_mut(world, client)?;
    let bag = holding(client, &level.ground, item)?;
    let pile = level.ground.get_mut(&bag)?;
    let place = pile.iter().position(|one| one.id == item)?;
    let taken = pile.remove(place);
    if pile.is_empty() {
        // Anyone's automatic mark on it goes (`Client::forget_gone_piles`).
        level.ground.remove(&bag);
    }
    Some(taken)
}

/// What is left in its bag of something partly taken up: `None` if all of it was.
pub(super) fn leave_on_ground(
    client: &Client,
    world: &mut ServerWorld,
    item: Id,
    rest: Option<Item>,
) {
    let Some(rest) = rest else {
        take_up(client, world, item);
        return;
    };
    let Some(level) = level_mut(world, client) else {
        return;
    };
    let bag = holding(client, &level.ground, item);
    let pile = bag.and_then(|bag| level.ground.get_mut(&bag));
    if let Some(one) = pile.and_then(|pile| pile.iter_mut().find(|one| one.id == item)) {
        *one = rest;
    }
}

/// Something in a bag in the player's reach, as it is: it stays there until
/// `take_up`.
pub(super) fn lying(
    client: &Client,
    world: &mut ServerWorld,
    item: Id,
) -> Result<Item, &'static str> {
    let (id, index, at) = standing_at(client).ok_or("not in a site")?;
    if let Some(find) = own_find(client, world, item, at) {
        return Ok(find.item);
    }
    let level = world.site(id).levels.get(&index).ok_or("nothing here")?;
    let bag = holding(client, &level.ground, item).ok_or("that isn't in reach")?;
    let found = level.ground[&bag].iter().find(|one| one.id == item);
    found.cloned().ok_or("that isn't in reach")
}

/// Everything in the bags in the player's reach, nearest first.
pub(crate) fn all_lying(client: &Client, world: &mut ServerWorld) -> Vec<Item> {
    let Some((site, index, at)) = standing_at(client) else {
        return Vec::new();
    };
    let size = client.size();
    let reach = super::reach::Reach {
        site,
        index,
        at,
        size,
    };
    reach.all(world)
}

/// The player's own quest item lying in reach, if `item` is it: it lies for
/// them alone (`quests::find_here`), so taking it takes nothing from a bag.
pub(super) fn own_find(
    client: &Client,
    world: &mut ServerWorld,
    item: Id,
    at: Spot,
) -> Option<crate::quests::Find> {
    let find = crate::quests::find_here(client, world)?;
    (find.item.id == item && in_reach(client.size(), at, find.at)).then_some(find)
}
