//! The Way Inn's bar (tutorial plan PR 4): a barkeep within a trade's reach
//! trades as a shop (`shared::trade::bar_menu`): a menu of drinks in their
//! vessels, made afresh each time a trade opens, which never runs out, at a
//! shop's rates to a stranger, settled by `settle.rs` as any shop's (which
//! raises the tutorial's Bought). Barkeeps only sell.

use shared::id::Id;
use shared::item::MadeAt;
use shared::mob::Occupation;
use shared::protocol::ServerMessage;
use shared::trade::{BAR_SHOP, bar_menu, in_reach};

use crate::ServerWorld;
use crate::connections::Client;
use crate::ids::new_id;
use crate::sites::ShopTerms;

/// Whether `with` is a barkeep at The Way Inn in the player's instance
/// (and seen by them, if theirs alone), within a trade's reach.
pub(super) fn barkeep_in_reach(client: &Client, world: &ServerWorld, with: Id) -> bool {
    let Some(visit) = client.visit.as_ref().filter(|visit| visit.id().is_inn()) else {
        return false;
    };
    let Some(population) = world.populations.0.get(&visit.population()) else {
        return false;
    };
    let Some(mob) = population.mobs.iter().find(|mob| mob.id == with) else {
        return false;
    };
    let barkeep = (mob.title.as_ref()).is_some_and(|title| title.occupation == Occupation::Barkeep);
    let theirs = mob.seen_by.is_none_or(|who| who == client.entity_id());
    barkeep && theirs && in_reach(visit.spot(), mob.spot)
}

/// The bar's side of the trade open with `with`, if they are a barkeep.
pub(super) fn bar_terms(client: &Client, world: &ServerWorld, with: Id) -> Option<ShopTerms> {
    let barkeep = (client.trade.shop.as_ref()).is_some_and(|shop| shop.with == with);
    let in_reach = barkeep_in_reach(client, world, with);
    (barkeep && !client.trade.bar.is_empty())
        .then(|| ShopTerms::bar(client.trade.bar.clone(), in_reach))
}

/// Opens a trade with the barkeep `with`: the menu is made and sent as a
/// shop's stock, then the trade opened as a shop's. `false` if the client
/// has gone.
pub(super) fn open_bar(client: &mut Client, world: &mut ServerWorld, with: Id) -> bool {
    let made: MadeAt = world.made_now();
    let menu: Vec<_> = (bar_menu(&mut new_id).into_iter())
        .map(|mut item| {
            item.made_at = Some(made);
            item
        })
        .collect();
    client.trade.bar = menu.clone();
    let items = client.as_seen(menu);
    client.link.send(&ServerMessage::TradeStock { with, items })
        && super::trade_opened(client, with, None, BAR_SHOP)
}
