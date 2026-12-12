//! The names Tab completes from: players known to the client (conversation
//! tabs, the last teller, other players in sight) for `/tell` and `@`, and
//! who can be traded with (`common::TradePartners`, none greyed) for `/trade`,
//! and the group's members and invites for `/group`.

use super::state::{Chat, TabKey};
use crate::common::{OwnGroup, TradePartners};

/// Players' names known, alphabetical (case ignored), each once by
/// `shared::name::key`, never the player's own.
pub(super) fn player_names<'a>(chat: &'a Chat, seen: impl Iterator<Item = &'a str>) -> Vec<String> {
    let tabs = chat.tabs.iter().filter_map(|tab| match &tab.key {
        TabKey::Tell(name) => Some(name.as_str()),
        TabKey::Global | TabKey::Group => None,
    });
    let known = tabs.chain(chat.last_teller.as_deref()).chain(seen);
    let own = chat.own_name.as_deref().map(shared::name::key);
    let mut names: Vec<String> = Vec::new();
    let mut keys = Vec::new();
    for name in known {
        let key = shared::name::key(name);
        if Some(&key) == own.as_ref() || keys.contains(&key) {
            continue;
        }
        keys.push(key);
        names.push(name.to_owned());
    }
    names.sort_by_key(|name| name.to_lowercase());
    names
}

/// The group's other members' names (`remove`, `promote`), in its order.
pub(super) fn member_names(group: &OwnGroup) -> Vec<String> {
    (group.members.iter())
        .filter(|member| Some(member.id) != group.me)
        .map(|member| member.name.clone())
        .collect()
}

/// Who the group has invited (`cancel`), in its order.
pub(super) fn invited_names(group: &OwnGroup) -> Vec<String> {
    group.invited.iter().map(|(_, name)| name.clone()).collect()
}

/// Who can be traded with, in the dropdown's order, leaving out anyone set
/// never to trade.
pub(super) fn partner_names(partners: &TradePartners) -> Vec<String> {
    (partners.list.iter())
        .filter(|one| !one.never)
        .map(|one| one.name.clone())
        .collect()
}
