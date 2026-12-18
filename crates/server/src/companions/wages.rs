//! Hirelings' wages (companions plan PR 11): each tick the game minutes gone
//! by in the owner's world since the last are counted (only while they play,
//! and not across a change of world), and every whole day a hireling has
//! worked its pay is taken from the coins its owner carries: its wage (half
//! while kept at The Way Inn, taken from the room chest first: `chest_pay.rs`)
//! and its share owed of coins picked up. Pay that can't be found lowers its
//! morale (`morale.rs` sees it leave at 0); a day paid while it rests at the
//! inn, kept or waiting, moves it back towards a new hireling's.

use shared::companion::CompanionNews;
use shared::companion::morale_rules::DRIFT_A_DAY;
use shared::protocol::ServerMessage;
use shared::world::WorldSeed;

use crate::ServerWorld;
use crate::connections::Client;

/// The most game minutes counted at once (a stall, or the clock moved by
/// hand), so a hireling never asks for weeks at a time: three days.
const MOST_MINUTES: f64 = 3.0 * 24.0 * 60.0;

/// The world and its game minute the client's hirelings were last counted to.
pub(crate) type WageClock = Option<(WorldSeed, f64)>;

/// Whole game minutes since the client's clock, which moves on by them; none
/// when it starts or the world changed.
fn minutes_gone(clock: &mut WageClock, world: &ServerWorld) -> u32 {
    let now = world.minutes();
    match *clock {
        Some((seed, last)) if seed == world.seed && now >= last => {
            let whole = (now - last).floor();
            if whole < 1.0 {
                return 0;
            }
            *clock = Some((seed, last + whole));
            whole.min(MOST_MINUTES) as u32
        }
        _ => {
            *clock = Some((world.seed, now));
            0
        }
    }
}

/// Counts the client's hirelings' time and pays what is due: those whose
/// day came round, by index (to tell and see whether they leave). `None` if
/// the client has gone.
pub(super) fn pay_wages(client: &mut Client, world: &mut ServerWorld) -> Option<Vec<usize>> {
    let minutes = minutes_gone(&mut client.companions.wage_clock, world);
    if minutes == 0 {
        return Some(Vec::new());
    }
    let (mut due, mut news, mut spent) = (Vec::new(), Vec::new(), false);
    for i in 0..client.companions.kept.len() {
        let days = client.companions.kept[i].save.companion.work(minutes);
        client.unsaved |= client.companions.kept[i].save.companion.is_paid();
        for _ in 0..days {
            let (one, paid) = pay_one(client, world, i);
            news.push(one);
            spent |= paid;
        }
        if days > 0 {
            due.push(i);
        }
    }
    for one in news {
        if !client.link.send(&ServerMessage::Companion(one)) {
            return None;
        }
    }
    (!spent || client.send_inventory()).then_some(due)
}

/// Pays one day of hireling `i`'s from the coins carried, or notes it
/// missed: what to tell, and whether coins were spent.
fn pay_one(client: &mut Client, world: &mut ServerWorld, i: usize) -> (CompanionNews, bool) {
    let save = &client.companions.kept[i].save;
    let (who, copper, kept) = (
        save.companion.id,
        save.companion.due(save.at_inn),
        save.at_inn,
    );
    // Kept at the inn, its retainer comes from the room chest first.
    let from_chest = kept && copper > 0 && super::chest_pay::pay_from_chest(client, world, copper);
    let mut inventory = client.inventory.clone();
    let made_at = Some(world.made_now());
    let paid = from_chest
        || copper == 0
        || (inventory.pay_coins(copper, world.stacks, made_at, &mut crate::ids::new_id)).is_ok();
    let resting = kept || client.companions.kept[i].save.waiting;
    let companion = &mut client.companions.kept[i].save.companion;
    if paid {
        if !from_chest {
            client.inventory = inventory;
        }
        companion.paid();
        // Paid while resting at the inn, morale settles back towards a new
        // hireling's (companions' home plan PR 3).
        if resting {
            companion.morale.drift(DRIFT_A_DAY);
        }
    } else {
        companion.missed();
    }
    (
        CompanionNews::Wage { who, copper, paid },
        paid && copper > 0 && !from_chest,
    )
}
