//! Completing `/group`: its subcommand, then the name it takes (`invite` a
//! player known, `remove` and `promote` a member, `cancel` someone invited),
//! the whole rest as the name, as `/trade`'s, double quotes optional.

use shared::chat::{GROUP_SUBCOMMANDS, Target, group_target};

use super::{Completion, Kind, Names};

/// What the end of a `/group` line completes to, before the matches are
/// narrowed: `None` for any other line, or a subcommand taking no name.
pub(super) fn group_part(text: &str, names: Names) -> Option<Completion> {
    let rest = text.strip_prefix('/')?;
    let (word, after) = rest.split_once(char::is_whitespace)?;
    if !word.eq_ignore_ascii_case("group") {
        return None;
    }
    let after = after.trim_start();
    let Some((sub, arg)) = after.split_once(char::is_whitespace) else {
        let head = &text[..text.len() - after.len()];
        let matches = GROUP_SUBCOMMANDS.iter().map(|sub| (*sub).to_owned());
        let matches = matches.collect();
        return Some(Completion::new(
            Kind::GroupSub,
            head,
            false,
            after.into(),
            matches,
        ));
    };
    let target = group_target(sub)?;
    let arg = arg.trim_start();
    let head = &text[..text.len() - arg.len()];
    let (open_quote, stem) = match arg.strip_prefix('"') {
        Some(quoted) if !quoted.contains('"') => (true, quoted),
        Some(_) => return None,
        None => (false, arg),
    };
    let matches = match target {
        Target::Player => names.players,
        Target::Member => names.members,
        Target::Invited => names.invited,
        Target::TradePartner => names.partners,
    };
    let kind = Kind::GroupName(target);
    Some(Completion::new(
        kind,
        head,
        open_quote,
        stem.into(),
        matches.to_vec(),
    ))
}

#[cfg(test)]
mod tests;
