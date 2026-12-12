//! Players bleeding (combat feedback plan PR 5): a mob's critical cut or stab
//! at enough weapon skill (`combat::Bleed::of`) leaves a wound, kept with
//! their fight (never saved) and shown as an effect with no bonuses
//! (`Source::Bleeding`), joining any they have. Once a second it harms them
//! (less on Easy, more on Hard) as discrete harm, not a drain the client
//! refills against: told to them as a hit by whoever gave it, to everyone
//! seeing them as bleeding, with blood under them, and killing them if it was
//! the last of their Health. Healing stanches it (`stanch`).

use shared::bonus::{Cancel, Source};
use shared::combat::{Bleed, HarmKind};
use shared::id::Id;
use shared::protocol::{Landed, ServerMessage};
use shared::vitals::{Points, Vital};

use super::super::Client;
use super::struck::killed;
use crate::ServerWorld;
use crate::combat::{Harm, health_left};

/// `bleed`, if a blow by `by` left one, lies on `client` from `tick`.
pub(super) fn lay_bleeding(client: &mut Client, bleed: Option<Bleed>, by: Id, tick: u64) {
    client.lay_bleeding(bleed, by, tick);
}

impl Client {
    /// `bleed`, if a blow by `by` left one, lies on them from `tick` (also
    /// the debug API's `server.bleed`).
    pub(crate) fn lay_bleeding(&mut self, bleed: Option<Bleed>, by: Id, tick: u64) {
        let client = self;
        let Some(bleed) = bleed else {
            return;
        };
        let bleed = match client.fight.bleed {
            Some((old, _)) => old.joined(bleed),
            None => bleed,
        };
        client.fight.bleed = Some((bleed, by));
        let (sheet, situation) = client.sheet_and_situation();
        sheet.add_effect(bleed.effect(tick), situation, tick);
        client.unsaved = true;
        client.send_sheet(tick);
    }
}

/// Ends any bleeding on `client` (healed, or killed): whether there was one.
pub(crate) fn stanch(client: &mut Client) -> bool {
    let was = client.fight.bleed.take().is_some();
    let effects = &mut client.sheet.effects.0;
    let before = effects.len();
    effects.retain(|effect| effect.source != Source::Bleeding);
    was || effects.len() != before
}

/// Every tick: `client`'s wound bleeds if it is due, and is forgotten once
/// it has stopped.
pub(crate) fn bleed(client: &mut Client, world: &mut ServerWorld, tick: u64) {
    let Some((mut bleed, by)) = client.fight.bleed else {
        return;
    };
    let due = bleed.due(tick);
    client.fight.bleed = (!bleed.stopped(tick)).then_some((bleed, by));
    if let Some(harm) = due {
        bleed_once(client, world, (harm, by), tick);
    }
}

/// `client` bleeds `harm` from the wound `by` gave them.
fn bleed_once(client: &mut Client, world: &mut ServerWorld, (harm, by): (Points, Id), tick: u64) {
    // Less on Easy, more on Hard and Ironman.
    let harm = client.playing_on().harm_taken(harm);
    if harm == Points::ZERO {
        return;
    }
    // Being hurt ends what it ends, as a blow does.
    client.cancel_effects(Cancel::Hurt, tick);
    let limits = client.limits(tick);
    let played = client.activity.played;
    client.sheet.vitals.hurt(harm, limits, tick, played);
    let left = health_left(&client.sheet.vitals, limits, tick);
    let me = client.entity_id();
    world.harmed.push(Harm {
        id: me,
        harm,
        left,
        told: [Some(me), None],
        struck: None,
        critical: false,
        how: HarmKind::Bleed,
    });
    if let Some(visit) = &client.visit {
        let level = (visit.id(), visit.index());
        world.blood.spill(level, visit.spot(), harm, tick);
    }
    client.link.send(&ServerMessage::AbilityLanded {
        who: Some(by),
        target: None,
        landed: Landed::Hit {
            harm,
            left,
            struck: None,
            critical: false,
            kind: HarmKind::Bleed,
        },
    });
    client.unsaved = true;
    if client.sheet.vitals.at(Vital::Health, limits, tick) == Points::ZERO {
        killed(client, world, tick);
        return;
    }
    client.send_vitals(tick);
}
