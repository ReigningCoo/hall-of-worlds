//! An arrow trap going off (traps plan PR 8): a volley of its arrows
//! (`shared::trap::volley`) loosed from where it is set at whoever set it
//! off, each spread a little and flying as a mob's shot does
//! (`connections::trapped::loose_trap_shot`), so it hits the first creature in its
//! way. Aimed in the level its mark is on: a player's own visit (a cutout in
//! the wilderness too), a mob's population. With no mark to aim at (a puzzle's
//! wrong part, someone gone since) it shoots straight out from its wall.

use shared::combat::Body;
use shared::creature::Size;
use shared::item::{Item, ItemKind};
use shared::item_form::ItemForm;
use shared::ranged::{Flight, roll_ammo};
use shared::spot::{CELL_SPAN, Spot};
use shared::trap::{SetTrap, arrow_ahead, arrow_from, arrow_shot, volley};

use super::catches::harmer_id;
use super::{TrapNow, TrapPlace, Victim};
use crate::ServerWorld;
use crate::connections::Client;
use crate::connections::trapped::{TrapShot, loose_trap_shot};
use crate::ids::new_id;
use crate::storage::SiteId;

/// `trap` (as it was before going off) on `place` shoots at `victim`. Whether
/// anything was loosed.
pub(super) fn shoot(
    world: &mut ServerWorld,
    clients: &mut [Client],
    (place, trap): (TrapPlace, &SetTrap),
    victim: Victim,
    now: TrapNow,
) -> bool {
    let count = volley(trap);
    let aimed = aim(world, clients, (place, trap), victim)
        .filter(|(_, from, target)| from != target)
        .or_else(|| straight_out(world, clients, (place, trap)));
    let Some((population, from, target)) = aimed else {
        return false;
    };
    let mut loosed_any = false;
    for number in 0..count {
        let Some(arrow) = next_arrow(trap, number) else {
            break;
        };
        let Some(ItemForm::Ammo(ammo)) = arrow.form.clone() else {
            break;
        };
        let Some((heading, loosed)) = arrow_shot(trap, &ammo, (from, target), (now.ms, number))
        else {
            break;
        };
        let Some(level) = world.populations.0.get(&population) else {
            break;
        };
        let height = Body::on(level.relief(), from, Size::Medium).height;
        let flight = Flight::new(
            level.level(),
            (from, height),
            heading,
            &loosed.launch,
            loosed.cap,
        );
        let shot = TrapShot {
            by: harmer_id(trap),
            item: arrow,
            flight,
            shot: loosed.shot,
        };
        loose_trap_shot(world, population, shot);
        loosed_any = true;
    }
    loosed_any
}

/// `aim` with no mark: straight out from the wall it is set in, on the level
/// a player is on if it is on several. None on a door or chest, which has no
/// way it faces.
fn straight_out(
    world: &ServerWorld,
    clients: &[Client],
    (place, trap): (TrapPlace, &SetTrap),
) -> Option<((SiteId, u32), Spot, Spot)> {
    let ahead = arrow_ahead(trap.at)?;
    let (x, y) = trap.at.cell();
    let cell = (i64::from(x), i64::from(y));
    let levels = world.on_levels((place.site, place.index, cell));
    let played = |on: (SiteId, u32)| {
        let mut visits = clients.iter().filter_map(|client| client.visit.as_ref());
        visits.any(|visit| visit.population() == on)
    };
    let &(on, (lx, ly)) = (levels.iter())
        .find(|(on, _)| played(*on))
        .or(levels.first())?;
    // The trap's cell in that level's own (a cutout's offset).
    let (dx, dy) = ((lx - cell.0) * CELL_SPAN, (ly - cell.1) * CELL_SPAN);
    let from = arrow_from(trap.at).offset(dx, dy);
    Some((on, from, ahead.offset(dx, dy)))
}

/// The population the shots fly on, where they leave from and where they
/// are aimed, in its cells' units.
fn aim(
    world: &ServerWorld,
    clients: &[Client],
    (place, trap): (TrapPlace, &SetTrap),
    victim: Victim,
) -> Option<((SiteId, u32), Spot, Spot)> {
    let from = arrow_from(trap.at);
    let (x, y) = trap.at.cell();
    match victim {
        Victim::Player(id) => {
            let client = clients
                .iter()
                .find(|c| c.entity_id() == id && !c.is_gone())?;
            let visit = client.visit.as_ref()?;
            // The trap's cell in the visit's own cells (a cutout's offset).
            let (vx, vy) = visit.visit_cell(place, (x, y))?;
            let (dx, dy) = (vx - i64::from(x), vy - i64::from(y));
            let from = from.offset(dx * CELL_SPAN, dy * CELL_SPAN);
            Some((visit.population(), from, visit.spot()))
        }
        Victim::Mob { place: on, id } => {
            let population = world.populations.0.get(&on)?;
            let mob = population.mobs.iter().find(|mob| mob.id == id)?;
            Some((on, from, mob.spot))
        }
        Victim::Nobody => None,
    }
}

/// Arrow `number` of the volley `trap` looses, as an item of its own: the one
/// put in, if it was loaded by hand, else of the trap's make.
fn next_arrow(trap: &SetTrap, number: u8) -> Option<Item> {
    let Some(stack) = trap.loaded_arrow(number) else {
        return trap_arrows(trap, 1);
    };
    let mut arrow = stack.clone();
    (arrow.id, arrow.count) = (new_id(), 1);
    Some(arrow)
}

/// `count` of `trap`'s arrows as an item: the same make every time for the
/// same trap (what disarming gives back too).
pub(super) fn trap_arrows(trap: &SetTrap, count: u8) -> Option<Item> {
    let mut rng = trap.id.seed().derive("disarmed arrows").rng();
    let ammo = roll_ammo(&mut rng, ItemKind::Arrow, None, None)?;
    let mut item = Item::new(new_id(), ItemKind::Arrow);
    item.form = Some(ItemForm::Ammo(ammo));
    item.count = u32::from(count);
    Some(item)
}
