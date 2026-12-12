//! What `/group` does in chat: alone it opens the Group panel; `invite` goes
//! to the server by the name typed (the server finds who); `cancel`,
//! `remove` and `promote` find who in the group as told (or say why not);
//! `leave` leaves; `chat` opens the Group tab and sends any words there. Who
//! may do what (only the leader invites, removes, promotes and cancels) is
//! the server's to judge.

use shared::chat::{ChatAsk, GroupCommand};
use shared::group::{GroupAsk, GroupRefusal};
use shared::id::Id;
use shared::lang::{Args, Lang};

use super::send::{Typed, worded};
use super::state::{Chat, Line};
use crate::common::OwnGroup;

/// What a `/group` command does: words for the group, which go on to be
/// checked and sent as any line (`Ok`), or what it does instead (`Err`).
pub(super) fn group_typed(
    command: GroupCommand,
    chat: &mut Chat,
    group: &OwnGroup,
    lang: &Lang,
    now: u64,
) -> Result<ChatAsk, Typed> {
    let found = match command {
        GroupCommand::Panel => return Err(Typed::GroupPanel),
        GroupCommand::Chat(words) => {
            let tab = chat.group_tab();
            chat.choose(tab);
            return Ok(ChatAsk::Group(words));
        }
        GroupCommand::Leave if !group.in_group() => Err(refusal(GroupRefusal::NoGroup)),
        GroupCommand::Leave => Ok(GroupAsk::Leave),
        GroupCommand::Invite(name) if name.is_empty() => Err(usage()),
        GroupCommand::Invite(name) => Ok(GroupAsk::Invite(name)),
        GroupCommand::Cancel(name) => who(&name, group, |name| group.invited_named(name))
            .map(GroupAsk::Cancel)
            .map_err(|why| why.unwrap_or_else(|| line("chat-group-not-invited", &name))),
        GroupCommand::Remove(name) => member(&name, group)
            .map(GroupAsk::Remove)
            .map_err(|why| why.unwrap_or_else(|| line("chat-group-not-member", &name))),
        GroupCommand::Promote(name) => member(&name, group)
            .map(GroupAsk::Promote)
            .map_err(|why| why.unwrap_or_else(|| line("chat-group-not-member", &name))),
    };
    match found {
        Ok(ask) => Err(Typed::Group(ask)),
        Err((id, args)) => {
            let chosen = chat.chosen;
            chat.add(chosen, Line::system(worded(lang, &id, &args), now));
            Err(Typed::Nothing)
        }
    }
}

/// A system line to say: its id and args.
type Said = (String, Args);

fn line(id: &str, name: &str) -> Said {
    (id.to_owned(), Args::new().text("name", name))
}

fn usage() -> Said {
    ("chat-group-usage".to_owned(), Args::new())
}

fn refusal(why: GroupRefusal) -> Said {
    let args = (why.args().iter()).fold(Args::new(), |args, (key, value)| args.text(key, value));
    (why.key().to_owned(), args)
}

/// Someone by name, found by `find`; `Err(None)` when nobody is called that,
/// `Err(Some(..))` when there is nothing to look in (or no name).
fn who(
    name: &str,
    group: &OwnGroup,
    find: impl FnOnce(&str) -> Option<Id>,
) -> Result<Id, Option<Said>> {
    if name.is_empty() {
        return Err(Some(usage()));
    }
    if !group.in_group() {
        return Err(Some(refusal(GroupRefusal::NoGroup)));
    }
    find(name).ok_or(None)
}

/// A member by name.
fn member(name: &str, group: &OwnGroup) -> Result<Id, Option<Said>> {
    who(name, group, |name| {
        group.member_named(name).map(|one| one.id)
    })
}
