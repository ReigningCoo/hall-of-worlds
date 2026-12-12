//! The open Group panel drawn from `common::OwnGroup`: who can be invited
//! (other players seen, not in the group, alphabetical) in the dropdown, then
//! the members (the leader's crown, offline ones faint) with Promote and
//! Remove for the leader (Promote only for one online), then invites waiting
//! with Cancel for the leader, the count against the server's limit, and
//! Leave. Invite is greyed when full, with nobody to invite, or for a member
//! not leading.

use bevy::prelude::*;
use shared::id::Id;

use super::state::{GroupPanel, Row};
use crate::common::{HoverName, Other, OwnGroup};
use crate::dom::Dom;

/// The dropdown's only line with nobody to invite.
pub(super) const NOBODY: &str = "Nobody to invite";

/// Other players in sight not in the group nor invited, by name.
pub(super) fn invitable<'a>(
    seen: impl Iterator<Item = (Id, &'a str)>,
    group: &OwnGroup,
) -> Vec<(Id, String)> {
    let mut found: Vec<(Id, String)> = seen
        .filter(|(id, _)| !group.has(*id) && Some(*id) != group.me)
        .map(|(id, name)| (id, name.to_owned()))
        .collect();
    found.sort_by_key(|(_, name)| name.to_lowercase());
    found.dedup_by_key(|(id, _)| *id);
    found
}

/// Keeps who can be invited up to date while the panel is open.
pub(super) fn list_invitable(
    others: Query<(&Other, &HoverName)>,
    group: Res<OwnGroup>,
    mut panel: ResMut<GroupPanel>,
) {
    if !panel.is_open() {
        return;
    }
    let seen = (others.iter())
        .filter(|(other, _)| other.player)
        .map(|(other, name)| (other.id, name.0.as_str()));
    let now = invitable(seen, &group);
    if now != panel.invitable {
        panel.invitable = now;
        if !panel
            .invitable
            .iter()
            .any(|(id, _)| Some(*id) == panel.chosen)
        {
            panel.chosen = panel.invitable.first().map(|(id, _)| *id);
        }
        panel.dirty = true;
    }
}

/// Draws the panel again when the group or who can be invited changes.
pub(super) fn show_panel(group: Res<OwnGroup>, mut panel: ResMut<GroupPanel>, mut dom: Dom) {
    if !panel.is_open() || !(panel.dirty || group.is_changed()) {
        return;
    }
    panel.dirty = false;
    let leads = group.leads();
    show_invite(&panel, &group, leads, &mut dom);
    dom.set_flag("group/alone", "hidden", group.in_group());
    dom.empty("group/members");
    let mut rows = Vec::new();
    for member in &group.members {
        let at = rows.len();
        dom.copy_template("group/member", "group/members", at);
        dom.set_text(&format!("group/name.{at}"), &member.name);
        if !member.online {
            dom.set(&format!("group/name.{at}"), "class", "faint");
        }
        let leader = Some(member.id) == group.leader;
        dom.set_flag(&format!("group/crown.{at}"), "hidden", !leader);
        let others = leads && Some(member.id) != group.me;
        dom.set_flag(&format!("group/promote.{at}"), "hidden", !others);
        dom.set_flag(&format!("group/promote.{at}"), "disabled", !member.online);
        dom.set_flag(&format!("group/remove.{at}"), "hidden", !others);
        rows.push(Row::Member(member.id));
    }
    for (id, name) in &group.invited {
        let at = rows.len();
        dom.copy_template("group/invited", "group/members", at);
        dom.set_text(&format!("group/invited_name.{at}"), name);
        dom.set_flag(&format!("group/cancel.{at}"), "hidden", !leads);
        rows.push(Row::Invited(*id));
    }
    panel.rows = rows;
    let count = format!("{} / {}", group.count(), group.size);
    dom.set_text("group/count", count);
    dom.set_flag("group/count", "hidden", !group.in_group());
    dom.set_flag("group/leave", "hidden", !group.in_group());
}

/// The dropdown of who can be invited, and Invite.
fn show_invite(panel: &GroupPanel, group: &OwnGroup, leads: bool, dom: &mut Dom) {
    let options: Vec<(String, String)> = match panel.invitable.is_empty() {
        true => vec![("none".to_owned(), NOBODY.to_owned())],
        false => (panel.invitable.iter().enumerate())
            .map(|(at, (_, name))| (at.to_string(), name.clone()))
            .collect(),
    };
    dom.set_options("group/who", options);
    let chosen = (panel.invitable.iter()).position(|(id, _)| Some(*id) == panel.chosen);
    let value = chosen.map_or("none".to_owned(), |at| at.to_string());
    dom.set("group/who", "value", &value);
    let can = leads && !panel.invitable.is_empty();
    dom.set_flag("group/who", "disabled", !can);
    dom.set_flag("group/invite", "disabled", !can || group.full());
}
