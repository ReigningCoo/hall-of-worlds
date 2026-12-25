//! Companions kept at The Way Inn (companions plan PR 5): those a character
//! owns but hasn't with them stay in their own rooms there, a hireling a
//! bed and a pet a basket (`shared::companion::Keeping`, counted from
//! `shared::inn::own_furniture`). At the inn they are called back
//! (`CompanionAsk::Call`, checked by `may_bring`) or left (`Leave`, checked
//! by a free bed or basket). Where they are seen is `room.rs`.

use shared::companion::{
    CompanionKind, CompanionRefusal, GroupSlots, Keeping, Limits, WithYou, may_bring,
};
use shared::furniture::Piece;
use shared::id::Id;

use crate::ServerWorld;
use crate::connections::Client;
use crate::storage::SiteId;

/// Every piece in the client's own rooms at the inn: their rooms' own and
/// what they put down (as kept by `world` while they are in the inn, else as
/// saved with them).
pub(super) fn own_pieces(client: &Client, world: &ServerWorld) -> Vec<Piece> {
    let kept = (client.character_id).and_then(|id| world.own_room(SiteId::InnRoom(id)));
    let room = kept.unwrap_or(&client.inn.room);
    shared::inn::own_furniture(client.inn.tiers, &room.placed)
}

/// How many the client's own rooms keep.
pub(super) fn keeping(client: &Client, world: &ServerWorld) -> Keeping {
    Keeping::of(&own_pieces(client, world))
}

/// The client's companions counted: with them, and kept at the inn.
pub(super) fn counted(client: &Client) -> (WithYou, WithYou) {
    let kinds = |at_inn: bool| {
        (client.companions.kept.iter())
            .filter(move |kept| kept.save.at_inn == at_inn)
            .map(|kept| kept.save.companion.kind)
    };
    (WithYou::of(kinds(false)), WithYou::of(kinds(true)))
}

/// How many hirelings the client has with them (escortees too): each takes a
/// place in their group.
pub(crate) fn hirelings_with(client: &Client) -> u8 {
    counted(client).0.hirelings
}

/// Whether one more of `kind` may be with the client, in a group of `size`
/// at most.
pub(super) fn may_come(
    client: &Client,
    kind: CompanionKind,
    size: u8,
) -> Result<(), CompanionRefusal> {
    let (with_you, _) = counted(client);
    may_come_with(client, kind, with_you, size)
}

/// As `may_come`, with these already with the client (counting ones about
/// to be).
pub(super) fn may_come_with(
    client: &Client,
    kind: CompanionKind,
    with_you: WithYou,
    size: u8,
) -> Result<(), CompanionRefusal> {
    let others = client.others_slots();
    let slots = GroupSlots {
        players: others.players.saturating_add(1),
        invites: others.invites,
        hirelings: others.hirelings.saturating_add(with_you.hirelings),
    };
    may_bring(
        kind,
        with_you,
        Limits::of(&client.sheet.skills),
        slots,
        size,
    )
}

/// Calls companion `id` from the inn to the client (`at_inn` off), in a
/// group of `size` at most: its id, or why not.
pub(super) fn call(client: &mut Client, id: Id, size: u8) -> Result<Id, CompanionRefusal> {
    at_the_inn(client)?;
    let (kind, at_inn) = whose(client, id)?;
    if at_inn {
        may_come(client, kind, size)?;
        set_at_inn(client, id, false);
    }
    Ok(id)
}

/// Leaves companion `id` at the inn, in a free bed or basket: its id, or
/// why not.
pub(super) fn leave(
    client: &mut Client,
    world: &ServerWorld,
    id: Id,
) -> Result<Id, CompanionRefusal> {
    at_the_inn(client)?;
    let (kind, at_inn) = whose(client, id)?;
    if !at_inn {
        let (_, kept) = counted(client);
        keeping(client, world).may_keep(kind, kept)?;
        set_at_inn(client, id, true);
    }
    Ok(id)
}

/// Refused unless the client is in The Way Inn.
fn at_the_inn(client: &Client) -> Result<(), CompanionRefusal> {
    let inside = (client.visit.as_ref()).is_some_and(|visit| visit.id().is_inn());
    inside.then_some(()).ok_or(CompanionRefusal::NotAtInn)
}

/// The kind of the client's companion `id` and whether it is kept at the
/// inn.
fn whose(client: &Client, id: Id) -> Result<(CompanionKind, bool), CompanionRefusal> {
    (client.companions.kept.iter())
        .find(|kept| kept.save.companion.id == id)
        .map(|kept| (kept.save.companion.kind, kept.save.at_inn))
        .ok_or(CompanionRefusal::NotYours)
}

fn set_at_inn(client: &mut Client, id: Id, at_inn: bool) {
    for kept in &mut client.companions.kept {
        if kept.save.companion.id == id {
            // Left, it no longer waits; called, it waits until they step
            // out onto a planet (`waiting`).
            kept.save.at_inn = at_inn;
            kept.save.waiting = !at_inn;
        }
    }
    client.unsaved = true;
    let doing = if at_inn { "left" } else { "called" };
    bevy::log::info!("{} {doing} companion {id:?} at the inn", client.in_log());
}

/// Whether taking `piece` out of the client's own rooms would leave a
/// companion kept there without its bed or basket.
pub(crate) fn keeps_someone(client: &Client, world: &ServerWorld, piece: &Piece) -> bool {
    let mut pieces = own_pieces(client, world);
    let Some(at) = pieces.iter().position(|one| one == piece) else {
        return false;
    };
    pieces.remove(at);
    let left = Keeping::of(&pieces);
    let (_, kept) = counted(client);
    kept.hirelings > left.beds || kept.pets > left.pet_beds
}

/// Whether the companions kept at the inn would each have a bed or basket
/// among `pieces` (the furniture of a room the client would move into).
pub(crate) fn kept_fit(client: &Client, pieces: &[Piece]) -> bool {
    let room = Keeping::of(pieces);
    let (_, kept) = counted(client);
    kept.hirelings <= room.beds && kept.pets <= room.pet_beds
}
