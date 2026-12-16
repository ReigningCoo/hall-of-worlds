//! A character gains a companion: so far only by developer tools
//! (`server.companion`), later by buying, taming and hiring (PRs 7, 8, 10).
//! It comes with them if `shared::companion::may_bring` lets it, else is
//! kept at The Way Inn if a bed or basket is free there (`may_own`), else
//! is refused.

use shared::companion::{Companion, CompanionKind, CompanionRefusal, may_own};
use shared::creature::CreatureKind;
use shared::id::Id;
use shared::rng::Seed;

use super::Kept;
use super::tell::tell_all;
use crate::ServerWorld;
use crate::connections::Client;
use crate::storage::CompanionSave;

/// A companion to give: its kind of creature and what its body is rolled
/// from (its gender as rolled).
#[derive(Clone, Copy, Debug)]
pub(crate) struct Rolled {
    /// Its kind of creature.
    pub(crate) creature: CreatureKind,
    pub(crate) seed: Seed,
}

/// Gives the client a companion of `kind` called `name`: its id, or why
/// they may not own it. Checked against their limits and a group of at most
/// `size` and the beds at the inn, unless `size` is `None` (developer tools
/// forcing it with them). It arrives beside them next tick, or in their room
/// at the inn.
pub(crate) fn give(
    client: &mut Client,
    world: &ServerWorld,
    (rolled, kind, name): (Rolled, CompanionKind, String),
    size: Option<u8>,
) -> Result<Id, CompanionRefusal> {
    let with_you = match size {
        Some(size) => {
            let brought = super::inn::may_come(client, kind, size);
            let (_, kept) = super::inn::counted(client);
            may_own(kind, brought, kept, super::inn::keeping(client, world))?
        }
        None => true,
    };
    let name = shared::name::checked(&name).map_err(|_| CompanionRefusal::BadName)?;
    let id = crate::ids::new_id();
    let owner = client
        .character_id
        .unwrap_or(shared::protocol::CharacterId(client.entity_id()));
    let companion = match kind {
        CompanionKind::Pet => Companion::pet(id, owner, name),
        CompanionKind::Hireling => Companion::hireling(id, owner, name, Default::default()),
        CompanionKind::Escort => Companion::escort(id, owner, name),
    };
    let gender = shared::mob::spawn_at(rolled.seed, rolled.creature, 0, (0, 0)).gender;
    let save = CompanionSave {
        companion,
        creature: rolled.creature,
        gender,
        seed: rolled.seed,
        out: false,
        at_inn: !with_you,
    };
    client.companions.kept.push(Kept::new(save));
    client.unsaved = true;
    bevy::log::info!("{} gained companion {id:?}", client.in_log());
    tell_all(client, world);
    Ok(id)
}
