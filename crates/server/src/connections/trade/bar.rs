//! The Way Inn's bar (tutorial plan PR 4): a barkeep within a trade's reach
//! trades as a shop (`shared::trade::bar_menu`): a menu of drinks in their
//! vessels, made afresh each time a trade opens, which never runs out, at a
//! shop's rates to a stranger, settled by `settle.rs` as any shop's (which
//! raises the tutorial's Bought). They and the waiters buy only empty
//! vessels sold there, back for their deposit (`ShopTrade::bar`); a waiter
//! sells nothing. Whoever is traded with waits for it (`hold`).

use shared::id::Id;
use shared::item::MadeAt;
use shared::mob::Occupation;
use shared::protocol::ServerMessage;
use shared::trade::{BAR_SHOP, bar_menu, in_reach};

use crate::ServerWorld;
use crate::connections::Client;
use crate::ids::new_id;
use crate::sites::ShopTerms;
use crate::sites::inn::{TRADING, hold_staff};

/// Whether `with` is a barkeep or waiter at The Way Inn in the player's
/// instance (and seen by them, if theirs alone), within a trade's reach.
pub(super) fn barkeep_in_reach(client: &Client, world: &ServerWorld, with: Id) -> bool {
    serving(client, world, with).is_some()
}

/// What `with` does, if they are a barkeep or waiter in reach.
fn serving(client: &Client, world: &ServerWorld, with: Id) -> Option<Occupation> {
    let visit = client.visit.as_ref().filter(|visit| visit.id().is_inn())?;
    let population = world.populations.0.get(&visit.population())?;
    let mob = population.mobs.iter().find(|mob| mob.id == with)?;
    let serves = |&does: &Occupation| matches!(does, Occupation::Barkeep | Occupation::Waiter);
    let does = (mob.title.as_ref()).map(|title| title.occupation);
    let theirs = mob.seen_by.is_none_or(|who| who == client.entity_id());
    does.filter(serves)
        .filter(|_| theirs && in_reach(visit.spot(), mob.spot))
}

/// The one of the inn's staff traded with stays where they are meanwhile.
pub(super) fn hold(client: &Client, world: &mut ServerWorld, with: Id) {
    if let Some(visit) = client.visit.as_ref().filter(|visit| visit.id().is_inn()) {
        hold_staff(world, visit.population(), with, TRADING);
    }
}

/// The bar's side of the trade open with `with`, if it is the bar's.
pub(super) fn bar_terms(client: &Client, world: &ServerWorld, with: Id) -> Option<ShopTerms> {
    let open = (client.trade.shop.as_ref()).is_some_and(|shop| shop.bar && shop.with == with);
    let in_reach = barkeep_in_reach(client, world, with);
    open.then(|| ShopTerms::bar(client.trade.bar.clone(), in_reach))
}

/// Opens a trade with the barkeep or waiter `with`: the menu is made (a
/// waiter's is empty) and sent as a shop's stock, then the trade opened as a shop's. `false` if the client
/// has gone.
pub(super) fn open_bar(client: &mut Client, world: &mut ServerWorld, with: Id) -> bool {
    let made: MadeAt = world.made_now();
    let sells = serving(client, world, with) == Some(Occupation::Barkeep);
    let menu: Vec<_> = (bar_menu(&mut new_id).into_iter())
        .filter(|_| sells)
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
