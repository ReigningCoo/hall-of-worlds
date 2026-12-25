//! Escortees as quest hirelings (companions plan PR 14): someone escorted,
//! once met, joins its quester as a companion of kind `Escort`, shown,
//! ordered and knocked out like any hireling but paid nothing. `quests::escort`
//! says when it joins and goes; it is never saved (`Companions::to_save`),
//! being made again from its quest, whose progress keeps its morale and time.

use shared::companion::{Companion, CompanionKind, CompanionNews, CompanionRefusal, Morale};
use shared::creature::CreatureKind;
use shared::gender::Gender;
use shared::id::Id;
use shared::protocol::ServerMessage;
use shared::rng::Seed;

use super::Kept;
use super::tell::{tell_all, tell_changed};
use crate::ServerWorld;
use crate::connections::Client;
use crate::storage::CompanionSave;

/// Someone escorted joining: its id (its mob's while waiting), name, body
/// and morale so far.
pub(crate) struct Joining {
    pub(crate) id: Id,
    pub(crate) name: String,
    pub(crate) creature: CreatureKind,
    pub(crate) gender: Gender,
    pub(crate) seed: Seed,
    pub(crate) morale: Morale,
}

/// Whether someone escorted could join the client, in a group of `size` at
/// most: a free hireling slot under Leading's limit and the group's slots.
pub(crate) fn escort_room(client: &Client, size: u8) -> Result<(), CompanionRefusal> {
    super::inn::may_come(client, CompanionKind::Escort, size)
}

/// Someone escorted joins the client, if there is room (`escort_room`). It
/// arrives beside them next tick.
pub(crate) fn join_escort(
    client: &mut Client,
    world: &ServerWorld,
    joining: Joining,
    size: u8,
) -> Result<(), CompanionRefusal> {
    if has_escort(client, joining.id) {
        return Ok(());
    }
    escort_room(client, size)?;
    let owner = client
        .character_id
        .unwrap_or(shared::protocol::CharacterId(client.entity_id()));
    let mut companion = Companion::escort(joining.id, owner, joining.name);
    companion.morale = joining.morale;
    let save = CompanionSave {
        companion,
        creature: joining.creature,
        gender: joining.gender,
        seed: joining.seed,
        out: false,
        at_inn: false,
        waiting: false,
        looks: None,
        quality: shared::item::Quality::Common,
        gear: None,
        skills: None,
        spellbook: None,
        recipes: Default::default(),
        stage: None,
    };
    client.companions.kept.push(Kept::new(save));
    bevy::log::info!("{} is escorting {:?}", client.in_log(), joining.id);
    tell_all(client, world);
    Ok(())
}

/// Whether `id` is with the client as someone escorted.
pub(crate) fn has_escort(client: &Client, id: Id) -> bool {
    escort(client, id).is_some()
}

/// The morale of `id`, someone escorted with the client.
pub(crate) fn escort_morale(client: &Client, id: Id) -> Option<Morale> {
    escort(client, id).map(|kept| kept.save.companion.morale)
}

/// The morale of `id`, someone escorted with the client, falls `by`, told.
/// `false` if the client has gone.
pub(crate) fn escort_morale_fall(client: &mut Client, world: &ServerWorld, id: Id, by: u8) -> bool {
    let mut kept = client.companions.kept.iter_mut();
    let Some(kept) = kept.find(|kept| is_escort(kept, id)) else {
        return true;
    };
    kept.save.companion.morale.fall(by);
    let save = kept.save.clone();
    tell_changed(client, world, &save)
}

/// Someone escorted parts from the client: home, off its planet's world
/// (`stays` behind, said so) or gone home alone (`!stays`, its quest failed,
/// said by `went_home`). `false` if the client has gone.
pub(crate) fn part_escort(
    client: &mut Client,
    world: &mut ServerWorld,
    id: Id,
    stays: bool,
) -> bool {
    let Some(i) = (client.companions.kept.iter()).position(|kept| is_escort(kept, id)) else {
        return true;
    };
    let name = client.companions.kept.remove(i).save.companion.name;
    world.take_escortee(id);
    let told = !stays
        || client
            .link
            .send(&ServerMessage::Companion(CompanionNews::StaysBehind {
                who: id,
                name,
            }));
    told && tell_all(client, world)
}

/// Says that `name` (`id`), someone escorted, has set off home alone.
/// `false` if the client has gone.
pub(crate) fn went_home(client: &mut Client, id: Id, name: String) -> bool {
    let news = CompanionNews::WentHome { who: id, name };
    client.link.send(&ServerMessage::Companion(news))
}

fn escort(client: &Client, id: Id) -> Option<&Kept> {
    (client.companions.kept.iter()).find(|kept| is_escort(kept, id))
}

fn is_escort(kept: &Kept, id: Id) -> bool {
    kept.save.companion.id == id && kept.save.companion.kind == CompanionKind::Escort
}
