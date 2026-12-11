//! What a typed line does (`shared::chat::parse`): plain words are said, or
//! told to the player whose tab is chosen; `/tell` opens or chooses their
//! tab; `/r` answers whoever last told the player something; `/help` lists
//! the commands; `/me` and `/claim` go to the server; anything else is "Command
//! not known", here.

use shared::chat::{ChatAsk, Command, MAX_CHAT, SystemLine, fits, parse};
use shared::lang::{Args, Lang};

use super::state::{Chat, Line};

/// The help's lines in `chat.ftl`, in order.
pub(super) const HELP: [&str; 6] = [
    "chat-help-say",
    "chat-help-tell",
    "chat-help-reply",
    "chat-help-me",
    "chat-help-claim",
    "chat-help-slash",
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

/// What to ask of the server for a line typed, if anything; the tabs and the
/// client's own lines are changed here. `now` is when, for those lines.
pub(super) fn typed(text: &str, chat: &mut Chat, lang: &Lang, now: u64) -> Option<ChatAsk> {
    let text = shared::chat::clean(text);
    if text.is_empty() {
        return None;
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
                return None;
            };
            let tab = chat.tell_tab(&to);
            chat.choose(tab);
            tell(to, words)
        }
        Command::Claim { code } => ChatAsk::Claim(code),
        Command::Help => {
            for id in HELP {
                let line = worded(lang, id, &Args::new());
                say_here(chat, line, now);
            }
            return None;
        }
        Command::Unknown(_) => {
            let id = SystemLine::UnknownCommand.key();
            say_here(chat, worded(lang, id, &Args::new()), now);
            return None;
        }
    };
    let words = match &ask {
        ChatAsk::Say(words) | ChatAsk::Me(words) => words,
        ChatAsk::Tell { text, .. } => text,
        ChatAsk::Claim(_) => return Some(ask),
    };
    if words.is_empty() {
        // `/tell name` alone only opens the tab.
        return None;
    }
    if !fits(words) {
        let args = Args::new().text("most", MAX_CHAT.to_string());
        let id = SystemLine::TooLong.key();
        say_here(chat, worded(lang, id, &args), now);
        return None;
    }
    Some(ask)
}
