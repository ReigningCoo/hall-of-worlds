//! Disarming (traps plan PR 6, `Ability::DisarmTrap`, asked for as
//! `TrapAsk::Disarm`): a known trap within a cell of the player, worked at
//! for `trap::work_ms`, then rolled by Traps › Disarming against how hard it
//! is (`trap::disarm`). Done, it is taken off its level and what it gives
//! back (`SetTrap::given_back`: the piece, an arrow trap's arrows) is left
//! on the ground by the player; failing badly sets it off on them (a
//! character's own catching no players). Moving or being harmed stops it
//! (`Client::stop_collecting`).

use bevy::prelude::*;
use shared::ability::Ability;
use shared::energy::ACTION_TICKS_PER_SECOND;
use shared::id::Id;
use shared::item::{Item, ItemKind};
use shared::item_form::ItemForm;
use shared::protocol::{Landed, ServerMessage};
use shared::ranged::roll_ammo;
use shared::skill::SkillId;
use shared::trap::{
    Back, DISARM_PRACTICE, DISARMING, Disarmed, SetTrap, TrapForm, disarm, disarm_per_mille, roll,
    work_ms,
};

use super::{TrapNow, TrapPlace, Victim, remove_trap, set_off, traps_on};
use crate::ServerWorld;
use crate::combat::{Act, Pending};
use crate::connections::Client;
use crate::ids::new_id;

/// Trap `id` if they know it and it is within a cell of them: where it is
/// kept, and it.
pub(super) fn known_in_reach(
    client: &Client,
    world: &mut ServerWorld,
    id: Id,
) -> Option<(TrapPlace, SetTrap)> {
    let visit = client.visit.as_ref()?;
    let (px, py) = visit.position();
    for place in visit.trap_places() {
        let Some(trap) = traps_on(world, place).iter().find(|t| t.id == id).cloned() else {
            continue;
        };
        let near = (visit.visit_cell(place, trap.at.cell()))
            .is_some_and(|(x, y)| (x - px).abs().max((y - py).abs()) <= 1);
        return (near && client.knows_trap(place, &trap)).then_some((place, trap));
    }
    None
}

/// Action ticks for `ms` of work.
pub(super) fn work_ticks(ms: u64) -> u64 {
    (ms * ACTION_TICKS_PER_SECOND as u64).div_ceil(1000)
}

/// Begins disarming trap `id`: whether the client is still there, and what
/// it cost.
pub(super) fn start_disarm(client: &mut Client, world: &mut ServerWorld, id: Id) -> (bool, u32) {
    let able = Ability::DisarmTrap.can_use(&client.inventory, &client.sheet);
    let Some((place, trap)) = known_in_reach(client, world, id).filter(|_| able) else {
        debug!("Not disarming {id:?}: not known, not in reach, or not able");
        return (true, 0);
    };
    let lands_in = work_ticks(work_ms(trap.piece));
    client.wind_up(Pending {
        target: client.entity_id(),
        act: Act::DisarmTrap(place, id),
        lands_at: world.action_clock.ticks() + lands_in,
    });
    let stayed = client.tell_started(&ServerMessage::AbilityStarted {
        who: None,
        ability: Ability::DisarmTrap,
        target: None,
        lands_in: lands_in as u32,
        ready_in: lands_in as u32,
    });
    (
        stayed,
        (lands_in * u64::from(client.speed)).min(u64::from(u32::MAX)) as u32,
    )
}

/// The work is done: the trap, if still there and in reach, is disarmed,
/// left alone or set off. `false` if the client has gone.
pub(crate) fn land_disarm(
    client: &mut Client,
    world: &mut ServerWorld,
    place: TrapPlace,
    id: Id,
) -> bool {
    let found = known_in_reach(client, world, id).filter(|(at, _)| *at == place);
    let Some((_, trap)) = found else {
        return landed(client, Landed::Fizzled);
    };
    let now = TrapNow::of(world);
    let me = client.entity_id();
    let skill = SkillId::find(DISARMING);
    let percent = skill.map_or(0, |skill| client.sheet.skills.percent(skill));
    let attributes = client.attributes_now();
    let chance = disarm_per_mille(
        percent,
        attributes.agility,
        attributes.intellect,
        trap.difficulty(),
    );
    let outcome = disarm(chance, roll(id, me, now.ms, "disarm"));
    debug!("Disarming {id:?} at {chance} per mille: {outcome:?}");
    practise(client, world, outcome);
    match outcome {
        Disarmed::Done => {
            remove_trap(world, place, id);
            client.forget_trap(place, id);
            for item in back_items(&trap) {
                crate::ground::put_down(client, world, item);
            }
            client.ground_told.again = true;
        }
        Disarmed::Failed => {}
        Disarmed::SetOff => {
            let clients = std::slice::from_mut(client);
            set_off(world, clients, (place, id), Victim::Player(me), now);
        }
    }
    landed(client, Landed::Disarmed(outcome))
}

/// What a disarmed `trap` leaves, as items.
pub(super) fn back_items(trap: &SetTrap) -> Vec<Item> {
    let mut items = Vec::new();
    for back in trap.given_back() {
        match back {
            Back::Piece(piece) => {
                let mut item = Item::new(new_id(), piece.kind());
                item.form = Some(ItemForm::Trap(TrapForm { piece }));
                item.quality = Some(trap.quality);
                item.coating = trap.coating.clone();
                items.push(item);
            }
            Back::Arrows(count) => {
                let mut rng = trap.id.seed().derive("disarmed arrows").rng();
                let Some(ammo) = roll_ammo(&mut rng, ItemKind::Arrow, None, None) else {
                    continue;
                };
                let mut item = Item::new(new_id(), ItemKind::Arrow);
                item.form = Some(ItemForm::Ammo(ammo));
                item.count = u32::from(count);
                items.push(item);
            }
        }
    }
    items
}

/// Traps › Disarming practised: a whole try's worth when it worked, half
/// otherwise.
fn practise(client: &mut Client, world: &ServerWorld, outcome: Disarmed) {
    let Some(skill) = SkillId::find(DISARMING) else {
        return;
    };
    let amount = match outcome {
        Disarmed::Done => DISARM_PRACTICE,
        _ => DISARM_PRACTICE / 2,
    };
    client.practise_skill(skill, amount, world.action_clock.ticks());
}

/// Tells the client its wind-up is over. `false` if it has gone.
pub(super) fn landed(client: &mut Client, landed: Landed) -> bool {
    client.link.send(&ServerMessage::AbilityLanded {
        who: None,
        target: None,
        landed,
    })
}
