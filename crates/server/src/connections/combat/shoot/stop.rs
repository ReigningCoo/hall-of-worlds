//! Where a shot stops (ranged weapons plan PR 5). On a mob it harms it
//! through its armour where it lands (`entities::shoot_mob`), practising the
//! shooter's skill; on another player it does nothing (there is no fighting
//! between players yet). Then what is left of it (`ranged::after_stop`:
//! arrows may break, clay shatters on anything hard) stays in a mob it hit,
//! if it is the kind to stick and the mob lives (found when it dies,
//! `entities::lodge`), or falls to the ground where it stopped, to be picked
//! up. Hard stops and hits are heard (`noise::Source::Impact`).

use shared::creature::Size;
use shared::id::Id;
use shared::item::Item;
use shared::item_form::ItemForm;
use shared::noise::Source;
use shared::protocol::{Landed, ServerMessage, ShotNews};
use shared::ranged::{Ending, Family, Stop, after_stop};
use shared::rng::Seed;
use shared::spot::Spot;

use super::InFlight;
use super::fly::{Present, tell};
use crate::ServerWorld;
use crate::connections::Client;
use crate::entities::{Shooter, lodge, make_noise, shoot_mob};

/// `shot` met `present`'s creature `index` `along` units into its flight.
pub(super) fn on_creature(
    clients: &mut [Client],
    i: usize,
    world: &mut ServerWorld,
    (shot, present): (&mut InFlight, &Present),
    (along, index): (u64, usize),
) {
    let at = shot.flight.at(along);
    let id = present.ids[index];
    if present.players[index].is_some() {
        land(
            clients,
            world,
            (shot, present),
            (at, Some(id)),
            (Stop::Flesh, None),
        );
        return;
    }
    let tick = world.action_clock.ticks();
    let shooter = &clients[i];
    let by = Shooter {
        id: shooter.entity_id(),
        position: shot.flight.from.cell(),
        fighter: shooter.fighter(),
        shot: shot.shot,
        from: shot.flight.from,
    };
    let Some((hit, armour)) = shoot_mob(world, (shot.place, shot.here), id, by, tick) else {
        land(
            clients,
            world,
            (shot, present),
            (at, None),
            (Stop::Floor, None),
        );
        return;
    };
    let shooter = &mut clients[i];
    shooter.practise(shot.shot.skill, hit.kind, tick);
    shooter.send_sheet(tick);
    shooter.link.send(&ServerMessage::AbilityLanded {
        who: None,
        target: Some(id),
        landed: Landed::Hit {
            harm: hit.harm,
            left: hit.left,
            struck: hit.struck,
        },
    });
    let stop = if armour { Stop::Armour } else { Stop::Flesh };
    let into = (hit.left > 0).then_some(id);
    land(
        clients,
        world,
        (shot, present),
        (at, Some(id)),
        (stop, into),
    );
}

/// `shot` reached its flight's end: a wall, or the floor where its momentum
/// gave out.
pub(super) fn at_end(
    clients: &mut [Client],
    world: &mut ServerWorld,
    shot: &mut InFlight,
    present: &Present,
) {
    let stop = match shot.flight.ending {
        Ending::Wall => Stop::Wall,
        Ending::Floor => Stop::Floor,
    };
    land(
        clients,
        world,
        (shot, present),
        (shot.flight.to, None),
        (stop, None),
    );
}

/// What is left of `shot` stopped at `at` (on someone, `on`), by `stop`:
/// into the mob `into` if it sticks, else on the ground; heard, and told.
fn land(
    clients: &mut [Client],
    world: &mut ServerWorld,
    (shot, present): (&InFlight, &Present),
    (at, on): (Spot, Option<Id>),
    (stop, into): (Stop, Option<Id>),
) {
    let left = remains(shot, stop);
    let kept = left.is_some();
    if let Some(item) = left {
        let item = match into.filter(|_| sticks(&item)) {
            Some(mob) => lodge(world, shot.place, mob, item),
            None => Some(item),
        };
        if let Some(item) = item {
            let level = world
                .site_mut(shot.ground)
                .levels
                .entry(shot.here)
                .or_default();
            crate::ground::drop_at(&mut level.ground, Size::Tiny, at, [item]);
        }
    }
    if stop != Stop::Floor {
        make_noise(world, shot.place, Source::Impact, at);
    }
    let news = ShotNews::Landed {
        id: shot.id,
        at,
        on,
        left: kept,
    };
    tell(clients, present, &ServerMessage::Shot(news));
}

/// What is left of the shot's item after `stop`: ammunition breaks or
/// shatters by chance (one roll, from the item's id and the stop); anything
/// thrown is whole (item health later).
fn remains(shot: &InFlight, stop: Stop) -> Option<Item> {
    let mut item = shot.item.clone();
    let Some(ammo) = item.ammo().copied() else {
        return Some(item);
    };
    let (a, b) = item.id.0.as_u64_pair();
    let seed = Seed::new(shot.launched).derive("shot stop");
    let mut rng = Seed::new(seed.at(&[a as i64, b as i64, stop as i64])).rng();
    item.form = Some(ItemForm::Ammo(after_stop(&ammo, stop, &mut rng)?));
    Some(item)
}

/// Whether it stays in a creature it hits: arrows, bolts and darts, thrown
/// blades and darts; shot, clubs, boomerangs and bolas fall at its feet.
fn sticks(item: &Item) -> bool {
    match &item.form {
        Some(ItemForm::Ammo(ammo)) => ammo.make.ammo.has_shaft(),
        Some(ItemForm::Blade(_)) => true,
        Some(ItemForm::Ranged(form)) => form.family() == Family::Dart,
        _ => false,
    }
}
