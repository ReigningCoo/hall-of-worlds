//! `/trade name`: who near enough is meant, as the trade window's dropdown
//! lists them (`common::TradePartners`): the one called exactly that (case
//! ignored), else the only one whose name begins with it. Or why not, as a
//! message of `chat.ftl` with its values.

use shared::id::Id;
use shared::lang::Args;

use crate::common::TradePartners;

/// Who to open the trade window on, or the line to say instead.
pub(super) fn trade_with(name: &str, partners: &TradePartners) -> Result<Id, (&'static str, Args)> {
    if name.is_empty() {
        return Err(("chat-trade-usage", Args::new()));
    }
    if partners.busy {
        return Err(("chat-trade-busy", Args::new()));
    }
    let wanted = name.to_lowercase();
    let list = &partners.list;
    let exact = list.iter().find(|one| one.name.to_lowercase() == wanted);
    let mut begun = list
        .iter()
        .filter(|one| one.name.to_lowercase().starts_with(&wanted));
    let only = match (begun.next(), begun.next()) {
        (Some(one), None) => Some(one),
        _ => None,
    };
    let Some(one) = exact.or(only) else {
        return Err(("chat-trade-nobody", Args::new().text("name", name)));
    };
    if one.never {
        return Err((
            "chat-trade-never",
            Args::new().text("name", one.name.clone()),
        ));
    }
    Ok(one.with)
}
