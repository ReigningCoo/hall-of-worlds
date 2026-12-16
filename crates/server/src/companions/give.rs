//! A character gains a companion: so far only by developer tools
//! (`server.companion`), later by buying, taming and hiring (PRs 4 to 6).
//! Who may be with them is checked by `shared::companion::may_bring`.

use shared::companion::{Companion, CompanionKind, CompanionRefusal, GroupSlots, Limits, WithYou};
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

/// Gives the client a companion of `kind` called `name`: its id, or why it
/// may not be with them. Checked against their limits and a group of at
/// most `size`, unless `size` is `None` (developer tools forcing it). It
/// arrives beside them next tick.
pub(crate) fn give(
    client: &mut Client,
    world: &ServerWorld,
    (rolled, kind, name): (Rolled, CompanionKind, String),
    size: Option<u8>,
) -> Result<Id, CompanionRefusal> {
    if let Some(size) = size {
        let kinds = client.companions.kept.iter().map(|k| k.save.companion.kind);
        let with_you = WithYou::of(kinds);
        let limits = Limits::of(&client.sheet.skills);
        let slots = GroupSlots {
            players: 1 + client.mates().len() as u8,
            invites: 0,
            hirelings: with_you.hirelings,
        };
        shared::companion::may_bring(kind, with_you, limits, slots, size)?;
    }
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
    };
    client.companions.kept.push(Kept { save, held: None });
    client.unsaved = true;
    bevy::log::info!("{} gained companion {id:?}", client.in_log());
    tell_all(client, world);
    Ok(id)
}
