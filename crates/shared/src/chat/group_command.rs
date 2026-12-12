//! Reading `/group` and `/g`: what the player asks of their group.

/// What `/group` asks for. Names are as typed (double quotes round one with
/// spaces may be left off); the client finds who they are.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GroupCommand {
    /// `/group` alone: the client opens its Group panel.
    Panel,
    /// `/group invite <name>`.
    Invite(String),
    /// `/group cancel <name>`: a pending invite.
    Cancel(String),
    /// `/group remove <name>`.
    Remove(String),
    /// `/group promote <name>`.
    Promote(String),
    /// `/group leave`.
    Leave,
    /// `/group chat [<words>]` or `/g <words>`: the client opens its Group
    /// chat tab, and sends the words there if any.
    Chat(String),
}

/// What the words after `/group` ask for, or the subcommand typed when it
/// isn't one.
pub(super) fn parse_group(rest: &str) -> Result<GroupCommand, String> {
    let (word, rest) = match rest.split_once(char::is_whitespace) {
        Some((word, rest)) => (word, rest.trim()),
        None => (rest, ""),
    };
    let name = || super::command::unquoted(rest).to_string();
    Ok(match word.to_lowercase().as_str() {
        "" => GroupCommand::Panel,
        "invite" => GroupCommand::Invite(name()),
        "cancel" => GroupCommand::Cancel(name()),
        "remove" | "kick" => GroupCommand::Remove(name()),
        "promote" => GroupCommand::Promote(name()),
        "leave" => GroupCommand::Leave,
        "chat" => GroupCommand::Chat(rest.into()),
        _ => return Err(word.into()),
    })
}
