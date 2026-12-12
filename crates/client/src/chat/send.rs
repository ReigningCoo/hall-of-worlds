//! What a typed line does (`shared::chat::parse`): plain words are said, or
//! told to the player whose tab is chosen; `/tell` opens or chooses their
//! tab; `/r` answers whoever last told the player something; `/help` lists
//! the commands; `/me` and `/claim` go to the server; `/trade` opens the trade
//! window (`trade`); anything else is "Command not known", here.

use shared::chat::{ChatAsk, Command, GroupCommand, MAX_CHAT, SystemLine, fits, parse};
use shared::id::Id;
use shared::lang::{Args, Lang};

use super::state::{Chat, Line};
use super::trade::trade_with;
use crate::common::TradePartners;

/// What a line typed does, besides what it changes in chat.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Typed {
    Nothing,
    /// Asks the server.
    Ask(ChatAsk),
    /// Opens the trade window on someone (`/trade`).
    Trade(Id),
}

impl Typed {
    /// What it asks of the server, if anything.
    #[cfg(test)]
    pub fn ask(self) -> Option<ChatAsk> {
        match self {
            Self::Ask(ask) => Some(ask),
            _ => None,
        }
    }
}

/// The help's lines in `chat.ftl`, in order.
pub(super) const HELP: [&str; 8] = [
    "chat-help-say",
    "chat-help-tell",
    "chat-help-reply",
    "chat-help-me",
    "chat-help-trade",
    "chat-help-claim",
    "chat-help-slash",
    "chat-help-tab",
];

/// A message of `chat.ftl` in words, or its id if it can't be worded.
pub(super) fn worded(lang: &Lang, id: &str, args: &Args) -> String {
    lang.render(id, args).unwrap_or_else(|_| id.to_owned())
}

/// Adds the client's own system line to the chosen tab.
fn say_here(chat: &mut Chat, text: String, now: u64) {
    let chosen = chat.chosen;
    chat.add(chosen, Line::system(text, now));
}

/// What a line typed does (asks of the server, or who to trade with); the
/// tabs and the client's own lines are changed here. `now` is when, for those
/// lines; `partners` who `/trade` can find.
pub(super) fn typed(
    text: &str,
    chat: &mut Chat,
    lang: &Lang,
    now: u64,
    partners: &TradePartners,
) -> Typed {
    let text = shared::chat::clean(text);
    if text.is_empty() {
        return Typed::Nothing;
    }
    let command = parse(&text);
    let said_out = text.starts_with('/') && !text.starts_with("//");
    // A claim code is never kept to step back to.
    if !matches!(command, Command::Claim { .. }) {
        chat.keep_sent(&text);
    }
    let tell = |to: String, words: String| ChatAsk::Tell { to, text: words };
    let ask = match command {
        // Plain words on a conversation's tab are told; `/say` is said.
        Command::Say(words) => match chat.told() {
            Some(to) if !said_out => tell(to.to_owned(), words),
            _ => ChatAsk::Say(words),
        },
        Command::Me(words) => ChatAsk::Me(words),
        Command::Tell { to, text: words } => {
            let tab = chat.tell_tab(&to);
            chat.choose(tab);
            tell(to, words)
        }
        Command::Reply(words) => {
            let Some(to) = chat.last_teller.clone() else {
                let nobody = worded(lang, "chat-no-reply", &Args::new());
                say_here(chat, nobody, now);
                return Typed::Nothing;
            };
            let tab = chat.tell_tab(&to);
            chat.choose(tab);
            tell(to, words)
        }
        Command::Claim { code } => ChatAsk::Claim(code),
        Command::Trade { with } => match trade_with(&with, partners) {
            Ok(id) => return Typed::Trade(id),
            Err((id, args)) => {
                say_here(chat, worded(lang, id, &args), now);
                return Typed::Nothing;
            }
        },
        Command::Help => {
            for id in HELP {
                let line = worded(lang, id, &Args::new());
                say_here(chat, line, now);
            }
            return Typed::Nothing;
        }
        Command::Group(GroupCommand::Chat(words)) => ChatAsk::Group(words),
        // The rest come with the Group panel (groups plan PR 2).
        Command::Group(_) | Command::Unknown(_) => {
            let id = SystemLine::UnknownCommand.key();
            say_here(chat, worded(lang, id, &Args::new()), now);
            return Typed::Nothing;
        }
    };
    let words = match &ask {
        ChatAsk::Say(words) | ChatAsk::Me(words) | ChatAsk::Group(words) => words,
        ChatAsk::Tell { text, .. } => text,
        ChatAsk::Claim(_) => return Typed::Ask(ask),
    };
    if words.is_empty() {
        // `/tell name` alone only opens the tab.
        return Typed::Nothing;
    }
    if !fits(words) {
        let args = Args::new().text("most", MAX_CHAT.to_string());
        let id = SystemLine::TooLong.key();
        say_here(chat, worded(lang, id, &args), now);
        return Typed::Nothing;
    }
    Typed::Ask(ask)
}
