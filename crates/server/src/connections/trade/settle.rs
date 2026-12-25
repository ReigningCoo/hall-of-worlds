//! Completing a trade: all of it at once (`shared::trade::complete`), then
//! what follows from it: what was bought but didn't fit into the receive box,
//! pets bought made companions,
//! the shop's new stock, standing in its town, and
//! Trading practice for a tip or a haggle (negative for a tip too big).

use bevy::prelude::*;
use shared::protocol::{ServerMessage, TradeEnd, TradeNews};
use shared::skill::SkillId;
use shared::trade::{Payment, Refusal, ShopTrade, TRADE_PRACTICE, complete as complete_trade};

use super::{TRADING, end, tell, terms_rates, trading};
use crate::ServerWorld;
use crate::connections::Client;
use crate::ids::new_id;
use crate::sites::{ShopTerms, traded_with};

/// Completes the open trade, or tells why not, leaving it open; pets bought
/// become the client's companions, in a group of `size` at most (refused
/// with no room for them all). `false` if the client has gone.
pub(super) fn complete(
    client: &mut Client,
    world: &mut ServerWorld,
    trade: ShopTrade,
    (terms, size): (&ShopTerms, u8),
) -> bool {
    let made = world.made_now();
    // Something sold may have been put on since it was put in the trade.
    let comes_off = (trade.selling.iter()).all(|share| client.may_take_off(share.item));
    if !comes_off {
        debug!("Refused completing a trade: something sold won't come off");
        return client.send_inventory()
            && tell(client, TradeNews::Refused(Refusal::NotForSale))
            && tell(client, TradeNews::State(trade));
    }
    let done = complete_trade(
        &trade,
        &terms.stock,
        &client.inventory,
        (terms_rates(client, terms), terms.kind),
        trading(client),
        world.stacks,
        Some(made),
        &mut new_id,
    );
    let done = match done {
        Ok(done) if !crate::companions::pets_fit(client, world, done.pets.len(), size) => {
            Err(Refusal::NoRoomForPet)
        }
        done => done,
    };
    let done = match done {
        Ok(done) => done,
        Err(why) => {
            debug!("Refused completing a trade: {why:?}");
            return tell(client, TradeNews::Refused(why)) && tell(client, TradeNews::State(trade));
        }
    };
    client.inventory = done.inventory;
    crate::companions::take_pets(client, world, done.pets, size);
    let overflowed = !done.received.is_empty();
    (client.trade.saved.received.items).extend(done.received);
    client.unsaved = true;
    if !trade.buying.is_empty() {
        crate::quests::tutorial::deed(client, shared::tutorial::Deed::Bought);
    }
    let things = (trade.buying.len() + trade.selling.len()) as u32;
    if let Some(town) = terms.town {
        crate::quests::traded_in(client, town, things);
    }
    let sold = (done.sold.as_slice(), made.minute);
    traded_with(world, terms, trade.with, done.stock.clone(), sold);
    let tick = world.action_clock.ticks();
    practise(client, done.payment, tick);
    if let (Payment::Tip { copper, .. }, Some(town)) = (done.payment, terms.town) {
        crate::quests::tipped(client, town, copper);
    }
    info!("{} traded, paying {}", client.in_log(), done.paid);
    client.update_speed(tick);
    let items = client.as_seen(done.stock);
    let why = TradeEnd::Completed {
        paid: done.paid,
        payment: done.payment,
    };
    end(client, trade.with, why)
        && client.send_inventory()
        && (client.link).send(&ServerMessage::TradeStock {
            with: trade.with,
            items,
        })
        && client.send_sheet(tick)
        && (!overflowed || tell(client, TradeNews::Received(client.trade.received().clone())))
}

/// Trading practice for a modest tip or a haggle, and negative practice for
/// a tip past `TIP_PERCENT`.
fn practise(client: &mut Client, payment: Payment, tick: u64) {
    let Some(skill) = SkillId::find(TRADING) else {
        return;
    };
    match payment {
        Payment::Exact => {}
        Payment::Tip { generous: true, .. } => {
            client.sheet.skills.unpractise(skill, TRADE_PRACTICE);
        }
        Payment::Tip { .. } | Payment::Haggled { .. } => {
            let amount = client.learning.skills.take(skill, TRADE_PRACTICE, tick);
            client.sheet.skills.practise(skill, amount);
            client.sheet.skills.used(skill, client.activity.played);
        }
    }
}
