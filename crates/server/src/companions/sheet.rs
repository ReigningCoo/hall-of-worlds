//! Companions' Character panels (companions' home plan PR 8): while one is
//! open (`CompanionAsk::Look` to `Unlook`) its `CompanionSheet` is told now
//! and whenever it changes (Health and Mana at most each second). Its things
//! can be changed (`gear_move`) only in its owner's room at The Way Inn,
//! with it there (`room_place`); anywhere else the panel is only to look at.

use shared::companion::{CompanionNews, CompanionRefusal, CompanionSheet};
use shared::id::Id;
use shared::protocol::ServerMessage;

use super::Kept;
use crate::connections::Client;
use crate::storage::SiteId;
use crate::{ServerWorld, TICKS_PER_SECOND};

/// A companion whose panel is open, and what was last told of it.
pub(crate) struct Looking {
    pub(super) who: Id,
    told: Option<(CompanionSheet, u64)>,
}

/// The client's own companion `who`.
fn kept_of(client: &Client, who: Id) -> Option<&Kept> {
    (client.companions.kept.iter()).find(|kept| kept.save.companion.id == who)
}

/// Where the client's companion `who` stands in their own room at The Way
/// Inn with them, waiting or kept there and up: the only place its things
/// are changed.
pub(super) fn room_place(
    client: &Client,
    world: &ServerWorld,
    who: Id,
) -> Result<(SiteId, u32), CompanionRefusal> {
    let kept = kept_of(client, who).ok_or(CompanionRefusal::NotYours)?;
    let save = &kept.save;
    if save.out {
        return Err(CompanionRefusal::Unconscious);
    }
    let visit = client.visit.as_ref().ok_or(CompanionRefusal::NotInRoom)?;
    let home = save.waiting || save.at_inn;
    let place = visit.population();
    let here = world.escortee_at(who).is_some_and(|(at, _)| at == place);
    match home && here && visit.inn_upstairs().is_some() {
        true => Ok(place),
        false => Err(CompanionRefusal::NotInRoom),
    }
}

/// What the client's companion `kept` is like now, for its panel.
fn sheet_of(client: &Client, world: &ServerWorld, kept: &Kept) -> CompanionSheet {
    let save = &kept.save;
    let who = save.companion.id;
    let view = world.companion_view(who).or_else(|| {
        let tick = world.action_clock.ticks();
        kept.held.as_ref().map(|mob| mob.panel_view(tick))
    });
    let (attributes, vitals, live) = match view {
        Some(view) => (Some(view.attributes), Some(view.vitals), view.gear),
        None => (None, None, None),
    };
    CompanionSheet {
        who,
        creature: save.creature,
        gender: save.gender,
        quality: save.quality,
        attributes,
        vitals,
        // Its gear as on its mob, else as saved: a pet's is its tack and
        // what that holds (PR 9).
        gear: live.or_else(|| save.gear.clone()),
        skills: save.skills.clone(),
        spellbook: save.spellbook.clone(),
        editable: room_place(client, world, who).is_ok(),
    }
}

/// Opens the panel on the client's companion `who`, telling it at once.
pub(super) fn look(client: &mut Client, world: &ServerWorld, who: Id) -> bool {
    if kept_of(client, who).is_none() {
        return super::tell::tell_refused(client, CompanionRefusal::NotYours);
    }
    let looking = &mut client.companions.looking;
    looking.retain(|one| one.who != who);
    looking.push(Looking { who, told: None });
    tell_sheets(client, world)
}

/// Closes the panel on `who`.
pub(super) fn unlook(client: &mut Client, who: Id) {
    client.companions.looking.retain(|one| one.who != who);
}

/// Has `who`'s open panel told again though nothing of it changes: the client
/// shows a thing moved before it hears, so one refused must be put back.
pub(super) fn tell_again(client: &mut Client, who: Id) {
    let looking = client.companions.looking.iter_mut();
    for one in looking.filter(|one| one.who == who) {
        one.told = None;
    }
}

/// Tells the client each open panel's companion that changed: at once for
/// anything but Health and Mana, which wait a second. `false` if it has gone.
pub(crate) fn tell_sheets(client: &mut Client, world: &ServerWorld) -> bool {
    if client.companions.looking.is_empty() {
        return true;
    }
    let tick = world.action_clock.ticks();
    let second = TICKS_PER_SECOND as u64;
    let looking = std::mem::take(&mut client.companions.looking);
    let mut kept = Vec::with_capacity(looking.len());
    let mut stayed = true;
    for mut one in looking {
        let Some(companion) = kept_of(client, one.who) else {
            continue; // Gone: its panel closes when the client hears.
        };
        let now = sheet_of(client, world, companion);
        let due = match &one.told {
            None => true,
            Some((told, at)) if *told != now => {
                let only_vitals = CompanionSheet {
                    vitals: told.vitals,
                    ..now.clone()
                } == *told;
                !only_vitals || tick >= at + second
            }
            Some(_) => false,
        };
        if due && stayed {
            let news = CompanionNews::Sheet(Box::new(now.clone()));
            stayed = client.link.send(&ServerMessage::Companion(news));
            one.told = Some((now, tick));
        }
        kept.push(one);
    }
    client.companions.looking = kept;
    stayed
}
