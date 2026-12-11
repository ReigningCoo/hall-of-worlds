//! Reading a typed line: plain words are said, `/` begins a command.

/// What a typed line asks for. Text is trimmed, and may be empty (nothing
/// to send).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Command {
    /// Said to everyone: plain words, `/say` or `/s`, or `//` for a line that
    /// begins with `/`.
    Say(String),
    /// `/tell`, `/t`, `/w` or `/whisper` a name (in double quotes when it has
    /// spaces), then the words: told to that player alone.
    Tell { to: String, text: String },
    /// `/r` or `/reply`: told to whoever last told the player something.
    Reply(String),
    /// `/me` or `/emote`: shown as something the speaker does.
    Me(String),
    /// `/claim <code>`: claiming a server with no Owner.
    Claim { code: String },
    /// `/help` or `/?`: the commands, listed by the client.
    Help,
    /// Any other command (or a tell with no name): the word typed after `/`.
    Unknown(String),
}

/// What a typed line asks for.
pub fn parse(line: &str) -> Command {
    let line = line.trim();
    let Some(command) = line.strip_prefix('/') else {
        return Command::Say(line.into());
    };
    if let Some(said) = command.strip_prefix('/') {
        return Command::Say(format!("/{}", said.trim_start()));
    }
    let (word, rest) = match command.split_once(char::is_whitespace) {
        Some((word, rest)) => (word, rest.trim()),
        None => (command, ""),
    };
    match word.to_lowercase().as_str() {
        "say" | "s" => Command::Say(rest.into()),
        "me" | "emote" => Command::Me(rest.into()),
        "r" | "reply" => Command::Reply(rest.into()),
        "claim" => Command::Claim { code: rest.into() },
        "help" | "?" => Command::Help,
        "tell" | "t" | "w" | "whisper" => match name_then_text(rest) {
            Some((to, text)) => Command::Tell { to, text },
            None => Command::Unknown(word.into()),
        },
        _ => Command::Unknown(word.into()),
    }
}

/// A name (one word, or several in double quotes) and the words after it.
fn name_then_text(rest: &str) -> Option<(String, String)> {
    let (name, text) = match rest.strip_prefix('"') {
        Some(quoted) => quoted.split_once('"').unwrap_or((quoted, "")),
        None => rest.split_once(char::is_whitespace).unwrap_or((rest, "")),
    };
    let name = name.trim();
    (!name.is_empty()).then(|| (name.into(), text.trim().into()))
}
