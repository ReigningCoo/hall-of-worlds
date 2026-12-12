//! Group mates sharing quests' dungeons (groups plan PR 5): who is inside
//! each copy, noted every tick, so a member going into a quest's dungeon
//! joins a mate already inside a copy of it, a copy is kept while anyone is
//! inside (a reset or the quest ending waits), and a kill there counts for
//! every mate on that level holding the quest.

use shared::id::Id;
use shared::quest::QuestId;
use std::collections::{BTreeMap, BTreeSet};

use crate::connections::Client;
use crate::storage::SiteId;
use crate::{ServerWorld, ServerWorlds};

/// Who is inside each quest dungeon copy of a world, and copies to forget
/// once nobody is.
#[derive(Default)]
pub(crate) struct Copies {
    inside: BTreeMap<SiteId, Vec<Id>>,
    to_forget: BTreeSet<SiteId>,
}

/// Notes, every tick, who is inside each quest dungeon copy, and forgets the
/// copies waiting for everyone to have left.
pub(crate) fn note_copies(clients: &[Client], worlds: &mut ServerWorlds) {
    for (id, world) in worlds.iter_mut() {
        let copies = &mut world.quests.copies;
        copies.inside.clear();
        let here = clients
            .iter()
            .filter(|c| !c.is_gone() && c.world == Some(id));
        for client in here {
            if let Some(site) = client.visit.as_ref().map(crate::sites::Visit::id)
                && matches!(site, SiteId::Quest { .. })
            {
                copies
                    .inside
                    .entry(site)
                    .or_default()
                    .push(client.entity_id());
            }
        }
        let empty: Vec<SiteId> = (copies.to_forget.iter())
            .filter(|site| !copies.inside.contains_key(site))
            .copied()
            .collect();
        for site in empty {
            world.quests.copies.to_forget.remove(&site);
            world.forget_site(site);
        }
    }
}

/// The copy of quest `id`'s dungeon a group mate of the client's is inside.
pub(super) fn mates_copy(client: &Client, world: &ServerWorld, id: QuestId) -> Option<SiteId> {
    let of_quest = |site: &SiteId| matches!(site, SiteId::Quest { quest, .. } if *quest == id);
    (world.quests.copies.inside.iter())
        .find(|(site, who)| of_quest(site) && who.iter().any(|&w| client.in_group_with(w)))
        .map(|(&site, _)| site)
}

/// Character `who` has just gone into `site`: noted at once, so a reset
/// this tick keeps it.
pub(super) fn went_in(world: &mut ServerWorld, site: SiteId, who: Id) {
    let inside = world.quests.copies.inside.entry(site).or_default();
    if !inside.contains(&who) {
        inside.push(who);
    }
}

/// Character `who` has just come out of `site`: noted at once, so it can be
/// forgotten this tick.
pub(super) fn went_out(world: &mut ServerWorld, site: SiteId, who: Id) {
    let copies = &mut world.quests.copies.inside;
    if let Some(inside) = copies.get_mut(&site) {
        inside.retain(|&w| w != who);
        if inside.is_empty() {
            copies.remove(&site);
        }
    }
}

/// Whether anyone is inside `site`.
pub(super) fn in_use(world: &ServerWorld, site: SiteId) -> bool {
    world.quests.copies.inside.contains_key(&site)
}

/// Forgets `site`, or once everyone inside has left.
pub(super) fn forget(world: &mut ServerWorld, site: SiteId) {
    if in_use(world, site) {
        world.quests.copies.to_forget.insert(site);
    } else {
        world.forget_site(site);
    }
}

/// A creature of `kind` killed on `place` (a quest dungeon's level) counts
/// too for those there in a group with one of `credited` (who shared in it)
/// and holding the quest.
pub(crate) fn credit_mates(
    clients: &mut [Client],
    world: &mut ServerWorld,
    place: (SiteId, u32),
    kind: shared::creature::CreatureKind,
    credited: &[Id],
) {
    let SiteId::Quest { quest, .. } = place.0 else {
        return;
    };
    let event = super::progress::Event::Killed {
        kind,
        site: None,
        dungeon: Some(quest),
    };
    let now = super::clock::unix_now();
    for client in clients.iter_mut() {
        let here = client.visit.as_ref().map(crate::sites::Visit::population);
        if here != Some(place)
            || credited.contains(&client.entity_id())
            || !client.character.quests.taken.contains_key(&quest)
            || !credited.iter().any(|&w| client.in_group_with(w))
        {
            continue;
        }
        super::progress::advance(client, world, event, now);
    }
}
