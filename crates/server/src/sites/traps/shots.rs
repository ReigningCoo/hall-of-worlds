//! An arrow trap going off (traps plan PR 8): a volley of its arrows
//! (`shared::trap::volley`) loosed from where it is set at whoever set it
//! off, each spread a little and flying as a mob's shot does
//! (`connections::trapped::loose_trap_shot`), so it hits the first creature in its
//! way. Aimed in the level its mark is on: a player's own visit (a cutout in
//! the wilderness too), a mob's population. Fire set off nothing to aim at.

use shared::combat::Body;
use shared::creature::Size;
use shared::item::{Item, ItemKind};
use shared::item_form::ItemForm;
use shared::ranged::{Flight, roll_ammo};
use shared::spot::{CELL_SPAN, Spot};
use shared::trap::{SetTrap, arrow_from, arrow_shot, volley};

use super::catches::harmer_id;
use super::{TrapNow, TrapPlace, Victim};
use crate::ServerWorld;
use crate::connections::Client;
use crate::connections::trapped::{TrapShot, loose_trap_shot};
use crate::ids::new_id;
use crate::storage::SiteId;

/// `trap` (as it was before going off) on `place` shoots at `victim`.
pub(super) fn shoot(
    world: &mut ServerWorld,
    clients: &mut [Client],
    (place, trap): (TrapPlace, &SetTrap),
    victim: Victim,
    now: TrapNow,
) {
    let count = volley(trap);
    let Some((population, from, target)) = aim(world, clients, (place, trap), victim) else {
        return;
    };
    let Some(arrow) = trap_arrows(trap, 1) else {
        return;
    };
    let Some(ItemForm::Ammo(ammo)) = arrow.form.clone() else {
        return;
    };
    for number in 0..count {
        let Some((heading, loosed)) = arrow_shot(trap, &ammo, (from, target), (now.ms, number))
        else {
            return;
        };
        let Some(level) = world.populations.0.get(&population) else {
            return;
        };
        let height = Body::on(level.relief(), from, Size::Medium).height;
        let flight = Flight::new(
            level.level(),
            (from, height),
            heading,
            &loosed.launch,
            loosed.cap,
        );
        let mut item = arrow.clone();
        item.id = new_id();
        let shot = TrapShot {
            by: harmer_id(trap),
            item,
            flight,
            shot: loosed.shot,
        };
        loose_trap_shot(world, population, shot);
    }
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
