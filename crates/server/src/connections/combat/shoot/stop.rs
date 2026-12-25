//! Where a shot stops (ranged weapons plan PR 5). On a mob it harms it
//! through its armour where it lands (`entities::shoot_mob`), practising the
//! shooter's skill; on another player it does nothing (there is no fighting
//! between players yet). Then what is left of it (`ranged::after_stop`:
//! arrows may break, clay shatters on anything hard) stays in a mob it hit,
//! if it is the kind to stick and the mob lives (found when it dies,
//! `entities::lodge`), or falls to the ground where it stopped, to be picked
//! up. Hard stops and hits are heard (`noise::Source::Impact`). PR 7: bolas,
//! nets and lassos catch the mob they hit (`hold.rs`); a boomerang meeting
//! nobody turns back, and anything on a line is pulled in (`back.rs`). PR 8:
//! a coated shot's poison gets into a mob it cuts or stabs (`wound_mob`).
//! Shields plan PR 4: one a mob's shield stops does no harm and falls at its
//! feet, as from anything hard; a pilum or angon so stopped lowers the
//! mob's Defence a while (`pierce_mob`).

use shared::coating::enters;
use shared::creature::Size;
use shared::id::Id;
use shared::item::Item;
use shared::item_form::ItemForm;
use shared::noise::Source;
use shared::protocol::{Landed, ServerMessage, ShotNews};
use shared::ranged::{Ending, Family, Stop, after_stop, pierces_shields, returns};
use shared::rng::Seed;
use shared::spot::Spot;

use super::InFlight;
use super::back::{pull_in, turn_back};
use super::fly::Present;
use super::hold::entangle;
use super::seen::tell_watching;
use crate::ServerWorld;
use crate::connections::Client;
use crate::entities::{
    Harmer, MobHit, Shooter, ShotOnMob, lodge, make_noise, pierce_mob, shoot_mob, wound_mob,
};
use crate::storage::SiteId;

/// `shot` met `present`'s creature `index` `along` units into its flight:
/// whether it flies on (pulled back on its line).
pub(super) fn on_creature(
    clients: &mut [Client],
    i: usize,
    world: &mut ServerWorld,
    (shot, present): (&mut InFlight, &Present),
    (along, index): (u64, usize),
) -> bool {
    let at = shot.flight.at(along);
    let id = present.ids[index];
    if present.players[index].is_some() {
        return finish(
            clients,
            (i, world),
            (shot, present),
            (at, Some(id)),
            (Stop::Flesh, None),
        );
    }
    let tick = world.action_clock.ticks();
    let shooter = &clients[i];
    let by = Shooter {
        id: shooter.entity_id(),
        position: shot.flight.from.cell(),
        fighter: shooter.fighter(),
        shot: shot.shot,
        from: shot.flight.from,
        member: None,
    };
    let landed = shoot_mob(world, (shot.place, shot.here), id, by, tick);
    let Some(ShotOnMob {
        hit,
        armour,
        blocked,
        placed,
    }) = landed
    else {
        return finish(
            clients,
            (i, world),
            (shot, present),
            (at, None),
            (Stop::Floor, None),
        );
    };
    if blocked && !placed && pierces_shields(&shot.item) {
        pierce_mob(world, shot.place, id, tick);
    }
    if !blocked {
        poison(&clients[i], world, (shot, id, &hit), tick);
    }
    let shooter = &mut clients[i];
    shooter.practise(shot.shot.skill, hit.kind, tick);
    shooter.send_sheet(tick);
    let landed = match blocked {
        true => Landed::Blocked,
        false => hit.landed(),
    };
    shooter.link.send(&ServerMessage::AbilityLanded {
        who: None,
        target: Some(id),
        landed,
    });
    if blocked {
        let on = (at, Some(id));
        return finish(
            clients,
            (i, world),
            (shot, present),
            on,
            (Stop::Armour, None),
        );
    }
    if hit.left > 0 && entangle(clients, (i, world), (shot, present), (id, &hit)) {
        return false;
    }
    let stop = if armour { Stop::Armour } else { Stop::Flesh };
    let into = (hit.left > 0).then_some(id);
    finish(
        clients,
        (i, world),
        (shot, present),
        (at, Some(id)),
        (stop, into),
    )
}

/// A coated `shot` that landed `hit` on mob `id` wipes off its coating's hit,
/// the poison getting in by a cut or stab that harmed (`wound_mob`).
fn poison(
    shooter: &Client,
    world: &mut ServerWorld,
    (shot, id, hit): (&mut InFlight, Id, &MobHit),
    tick: u64,
) {
    let Some(coating) = shot.item.spend_coating() else {
        return;
    };
    let damage = hit.struck.map(|struck| struck.damage);
    if hit.left == 0 || !enters(damage, hit.harm) {
        return;
    }
    let by = Harmer {
        id: shooter.entity_id(),
        position: shot.flight.from.cell(),
        kind: shooter.inventory.creature,
        member: None,
        struck: hit.struck,
        critical: false,
        how: shared::combat::HarmKind::Poison,
    };
    wound_mob(world, shot.place, id, &coating, by, tick);
}

/// `shot` reached its flight's end: a wall, or the floor where its momentum
/// gave out. A boomerang that fell short turns back. Whether it flies on.
pub(super) fn at_end(
    clients: &mut [Client],
    i: usize,
    world: &mut ServerWorld,
    shot: &mut InFlight,
    present: &Present,
) -> bool {
    let tick = world.action_clock.ticks();
    if shot.flight.ending == Ending::Floor && returns(&shot.item) {
        turn_back(shot, shot.flight.returning(), tick);
        return true;
    }
    let stop = match shot.flight.ending {
        Ending::Wall => Stop::Wall,
        Ending::Floor | Ending::Back => Stop::Floor,
    };
    let to = shot.flight.to;
    finish(
        clients,
        (i, world),
        (shot, present),
        (to, None),
        (stop, None),
    )
}

/// `shot` stopped at `at`: pulled back if it is on a line its thrower holds
/// within reach (heard if it struck something), else left there (`land`).
/// Whether it flies on.
fn finish(
    clients: &mut [Client],
    (i, world): (usize, &mut ServerWorld),
    (shot, present): (&mut InFlight, &Present),
    (at, on): (Spot, Option<Id>),
    (stop, into): (Stop, Option<Id>),
) -> bool {
    if pull_in(&clients[i], world, shot, at) {
        if stop != Stop::Floor {
            make_noise(world, shot.place, Source::Impact, at);
        }
        return true;
    }
    land(clients, world, (shot, present), (at, on), (stop, into));
    false
}

/// What is left of `shot` stopped at `at` (on someone, `on`), by `stop`:
/// into the mob `into` if it sticks, else on the ground; heard, and told.
pub(super) fn land(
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
            drop_left(world, shot, at, item);
        }
    }
    if stop != Stop::Floor {
        make_noise(world, shot.place, Source::Impact, at);
    }
    kindle_where(world, shot, at);
    let news = ShotNews::Landed {
        id: shot.id,
        at,
        on,
        left: kept,
    };
    tell_watching(clients, present, shot, news);
}

/// A burning shot stopping at `at` sets alight a flaming trap there (traps
/// plan PR 8), on a site's level (a cutout's in the wilderness not yet).
fn kindle_where(world: &mut ServerWorld, shot: &InFlight, at: Spot) {
    let (x, y) = at.cell();
    let cell = (i32::try_from(x), i32::try_from(y));
    if shot.shot.fire == 0 || shot.ground == SiteId::Wilderness {
        return;
    }
    let (Ok(x), Ok(y)) = cell else {
        return;
    };
    let place = crate::sites::traps::TrapPlace {
        site: shot.ground,
        index: shot.here,
    };
    let now = crate::sites::traps::TrapNow::of(world);
    crate::sites::traps::kindle(world, place, (x, y), now.ms);
}

/// `item` left on the ground at `at` on `shot`'s level.
pub(super) fn drop_left(world: &mut ServerWorld, shot: &InFlight, at: Spot, item: Item) {
    let at = world.on_ground(shot.ground, at);
    let level = (world.site_mut(shot.ground).levels)
        .entry(shot.here)
        .or_default();
    crate::ground::drop_at(&mut level.ground, Size::Tiny, at, [item]);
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
