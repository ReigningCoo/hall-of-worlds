//! A player struck by a mob's shot (ranged weapons plan PR 9): harmed
//! through their armour where it lands (`Fighter::shot_harm`, from where it
//! was loosed and the way they face), less on Easy and more on Hard, as a
//! mob's blow would be (`struck`), and told who hit them. Their held shield
//! may stop it (shields plan PR 4), more often when they see it coming (the
//! shooter in their field of view): no harm, the shield's leaf practised,
//! and a pilum or angon so stopped lowers their Defence a while.

use shared::combat::{Critical, Fighter, Guard, ShotHit, Wielded, critical_harm, placed_block};
use shared::creature::CreatureKind;
use shared::durability::Striking;
use shared::id::Id;
use shared::item::Inventory;
use shared::protocol::{Landed, ServerMessage};
use shared::ranged::{Stop, pierced, pierces_shields};
use shared::sheet::Attributes;
use shared::shield::Family;
use shared::vitals::Points;

use super::super::struck::struck;
use super::InFlight;
use crate::ServerWorld;
use crate::combat::luck;
use crate::connections::Client;

/// Who loosed a mob's shot: its id, kind, attributes and a hireling's sheet.
pub(super) type Shooter<'a> = (
    Id,
    CreatureKind,
    &'a Attributes,
    Option<&'a shared::skill::Skills>,
);

/// `shot`, loosed by mob `mob` (a `kind` with `attributes`), strikes
/// `client`: how it stopped (armour or flesh), for whether it breaks.
pub(super) fn shot_player(
    client: &mut Client,
    world: &mut ServerWorld,
    (shot, (mob, kind, attributes, skills)): (&InFlight, Shooter),
    tick: u64,
) -> Stop {
    let Some(body) = client.body(world).filter(|_| !client.died_on(tick)) else {
        return Stop::Flesh;
    };
    let wielded = Wielded::of(&Inventory::default());
    let mut shooter = Fighter::mob(kind, attributes, wielded, &[], Guard::NONE);
    shooter.skills = skills;
    let target = client.entity_id();
    let mut rng = luck(tick, mob, target);
    let seen = client.cone().is_none_or(|cone| cone.sees(shot.flight.from));
    let where_it_is = ((shot.flight.from, body.at, client.heading), seen);
    // A shield standing on the ground in its way first (shields plan PR 8).
    let placed = (client.visit.as_ref())
        .map(|visit| crate::ground::placed_on(world, (visit.ground_site(), visit.index())))
        .unwrap_or_default();
    let crouched = (client.inventory.creature, client.size(), body.at);
    if let Some(family) = placed_block(&placed, crouched, shot.flight.from, &mut rng) {
        let stopped = (shot, mob, kind, Some(family));
        return blocked_by_shield(client, world, stopped, (true, tick));
    }
    let ShotHit {
        hit,
        armour,
        fire,
        blocked,
    } = shooter.shot_harm(&shot.shot, &client.defender(tick), where_it_is, &mut rng);
    // Their armour or shield wears by it (durability plan PR 3).
    let by = Striking::shot(&shot.shot, hit.struck);
    let owed = &mut client.activity.wear_owed;
    if (client.inventory).wear_struck(owed, &hit.met, by, None) {
        client.send_inventory();
    }
    if blocked {
        return blocked_by_shield(client, world, (shot, mob, kind, hit.shield), (false, tick));
    }
    // A critical by skill doubles the shot's own harm, not its fire.
    let critical = Critical::of_skill(hit.skilled);
    let harm = critical_harm(hit.harm, critical);
    let critical = critical.is_some();
    // A critical cut or stab may leave them bleeding (combat feedback plan
    // PR 5), by the shot's own harm.
    let bleed = shared::combat::Bleed::of(critical, hit.struck, harm, hit.skill, tick);
    let harm = Points(harm.milli().saturating_add(fire.milli()));
    // Less on Easy, more on Hard and Ironman.
    let harm = client.playing_on().harm_taken(harm);
    let left = struck(
        client,
        world,
        (harm, hit.struck, hit.shield),
        (kind, critical),
        tick,
    );
    if left > 0 {
        super::super::bleed::lay_bleeding(client, bleed, mob, tick);
    }
    client.link.send(&ServerMessage::AbilityLanded {
        who: Some(mob),
        target: None,
        landed: Landed::Hit {
            harm,
            left,
            struck: hit.struck,
            critical,
            kind: shared::combat::HarmKind::Blow,
        },
    });
    if armour { Stop::Armour } else { Stop::Flesh }
}

/// `shot` by mob `mob` (a `kind`) stopped by `client`'s shield, held or slung: the leaf
/// practised, a pilum's effect laid on, and told. It stops as on anything
/// hard. One standing on the ground (`placed`) does neither: no one held it.
fn blocked_by_shield(
    client: &mut Client,
    world: &mut ServerWorld,
    (shot, mob, kind, shield): (&InFlight, Id, CreatureKind, Option<Family>),
    (placed, tick): (bool, u64),
) -> Stop {
    let shield = shield.filter(|_| !placed);
    if !placed && pierces_shields(&shot.item) {
        let (sheet, situation) = client.sheet_and_situation();
        sheet.add_effect(pierced(tick), situation, tick);
        client.refresh_attributes(tick);
        client.unsaved = true;
    }
    struck(
        client,
        world,
        (Points::ZERO, None, shield),
        (kind, false),
        tick,
    );
    client.link.send(&ServerMessage::AbilityLanded {
        who: Some(mob),
        target: None,
        landed: Landed::Blocked,
    });
    Stop::Armour
}
