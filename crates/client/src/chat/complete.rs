//! Tab completion in the chat box, as pure rules: what the end of the line
//! can complete to (a command word, the name a command takes first, a
//! `/group` subcommand and its name, or a player after `@`), the grey rest shown after the text, cycling through the
//! matches, typing through them and taking one. `suggest` runs it on the box.

use shared::chat::{COMMANDS, Target, complete_alone, group_alone, target_of};

mod group;
use group::group_part;

/// What is being completed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Kind {
    /// A command's word after `/`.
    Command,
    /// The name a command takes first (`/tell`, `/trade`).
    Target(Target),
    /// A player's name after `@`.
    At,
    /// A `/group` subcommand.
    GroupSub,
    /// The name a `/group` subcommand takes.
    GroupName(Target),
}

/// A suggestion showing: what it completes and the matches to cycle through.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Completion {
    pub kind: Kind,
    /// The line before the word completed, kept as it is.
    pub head: String,
    /// The word was begun with a double quote.
    pub open_quote: bool,
    /// What is typed of the word (without the quote).
    pub stem: String,
    /// Every match, whole, in order.
    pub matches: Vec<String>,
    /// The one shown.
    pub at: usize,
}

/// The names to complete from.
#[derive(Clone, Copy, Debug)]
pub(super) struct Names<'a> {
    /// Players' names known (`/tell`, `@`), alphabetical.
    pub players: &'a [String],
    /// Who can be traded with, in the dropdown's order, none greyed.
    pub partners: &'a [String],
    /// The group's other members (`/group remove`, `promote`).
    pub members: &'a [String],
    /// Who the group has invited (`/group cancel`).
    pub invited: &'a [String],
}

/// Whether `name` begins with `stem`, case ignored.
fn starts(name: &str, stem: &str) -> bool {
    name.to_lowercase().starts_with(&stem.to_lowercase())
}

/// What the end of `text` can complete to, if anything (`None` with no
/// match that adds anything).
pub(super) fn complete(text: &str, names: Names) -> Option<Completion> {
    let found = group_part(text, names)
        .or_else(|| command_or_target(text, names))
        .or_else(|| at_name(text, names))?;
    let mut found = found;
    found.matches.retain(|name| starts(name, &found.stem));
    let adds = (0..found.matches.len()).any(|at| {
        let one = Completion {
            at,
            ..found.clone()
        };
        !one.suggestion().is_empty()
    });
    adds.then(|| {
        // The first that adds something, so the first Tab shows something.
        let first = (0..found.matches.len()).find(|&at| {
            let one = Completion {
                at,
                ..found.clone()
            };
            !one.suggestion().is_empty()
        });
        found.at = first.unwrap_or(0);
        found
    })
}

/// A command word, or the first name after a command that takes one.
fn command_or_target(text: &str, names: Names) -> Option<Completion> {
    let rest = text
        .strip_prefix('/')
        .filter(|rest| !rest.starts_with('/'))?;
    let word = rest.split(char::is_whitespace).next().unwrap_or("");
    let after = &rest[word.len()..];
    if after.trim().is_empty() && (after.is_empty() || target_of(word).is_none()) {
        // Spaces after a partial word are left off.
        let stem = word.to_owned();
        let matches = COMMANDS.iter().map(|name| (*name).to_owned()).collect();
        return Some(Completion::new(Kind::Command, "/", false, stem, matches));
    }
    let target = target_of(word)?;
    let arg = after.trim_start();
    let head = &text[..text.len() - arg.len()];
    let (open_quote, stem) = match arg.strip_prefix('"') {
        Some(quoted) => (true, quoted),
        None => (false, arg),
    };
    // Still in the first word: a quote not yet closed, or (but for `/trade`,
    // which takes the whole rest) no space yet.
    let first = match open_quote {
        true => !stem.contains('"'),
        false => target == Target::TradePartner || !stem.contains(char::is_whitespace),
    };
    if !first {
        return None;
    }
    let matches = match target {
        Target::Player => names.players,
        Target::TradePartner => names.partners,
        Target::Member => names.members,
        Target::Invited => names.invited,
    };
    let kind = Kind::Target(target);
    Some(Completion::new(
        kind,
        head,
        open_quote,
        stem.into(),
        matches.to_vec(),
    ))
}

/// A player's name after an `@` at the start of the line or after something
/// that isn't a letter or digit, the last thing in it.
fn at_name(text: &str, names: Names) -> Option<Completion> {
    let at = text.rfind('@')?;
    let stem = &text[at + 1..];
    if stem.contains(char::is_whitespace) {
        return None;
    }
    let before = text[..at].chars().next_back();
    if before.is_some_and(char::is_alphanumeric) {
        return None;
    }
    let head = &text[..=at];
    let players = names.players.to_vec();
    Some(Completion::new(Kind::At, head, false, stem.into(), players))
}

impl Completion {
    fn new(kind: Kind, head: &str, open_quote: bool, stem: String, matches: Vec<String>) -> Self {
        Self {
            kind,
            head: head.to_owned(),
            open_quote,
            stem,
            matches,
            at: 0,
        }
    }

    fn name(&self) -> &str {
        &self.matches[self.at]
    }

    /// The match shown goes in double quotes: a name with spaces after a
    /// command.
    fn quoted(&self) -> bool {
        matches!(self.kind, Kind::Target(_) | Kind::GroupName(_))
            && self.name().contains(char::is_whitespace)
    }

    /// The line as the box holds it while the suggestion shows.
    pub fn shown(&self) -> String {
        let quote = if self.open_quote { "\"" } else { "" };
        format!("{}{quote}{}", self.head, self.stem)
    }

    /// The opening quote still to come: nothing typed of the name yet.
    fn opens(&self) -> bool {
        self.quoted() && !self.open_quote && self.stem.is_empty()
    }

    /// The grey rest after the line (with the quotes round a name with
    /// spaces, the opening one only while nothing of it is typed).
    pub fn suggestion(&self) -> String {
        let typed = self.stem.chars().count();
        let mut rest: String = self.name().chars().skip(typed).collect();
        if self.quoted() {
            rest.push('"');
        }
        if self.opens() {
            rest.insert(0, '"');
        }
        rest
    }

    /// The line with the suggestion put in (and a space after, by Space).
    pub fn taken(&self, space: bool) -> String {
        let quote = if self.quoted() { "\"" } else { "" };
        let space = if space { " " } else { "" };
        format!("{}{quote}{}{quote}{space}", self.head, self.name())
    }

    /// Tab (or Shift+Tab, `back`): the next (or the one before), wrapping.
    pub fn cycle(&mut self, back: bool) {
        let count = self.matches.len();
        self.at = match back {
            true => (self.at + count - 1) % count,
            false => (self.at + 1) % count,
        };
    }

    /// Typing `typed` over the suggestion: if it is its next character (case
    /// ignored), the line it makes, written as the suggestion has it; the
    /// matches still fitting are kept. `None` if it isn't.
    pub fn type_through(&mut self, typed: char) -> Option<String> {
        let next = self.suggestion().chars().next()?;
        if !next.to_lowercase().eq(typed.to_lowercase()) {
            return None;
        }
        if self.opens() {
            self.open_quote = true;
            return Some(self.shown());
        }
        if self.stem.chars().count() >= self.name().chars().count() {
            // The closing quote: the whole name goes in properly.
            return Some(self.taken(false));
        }
        self.stem.push(next);
        let name = self.name().to_owned();
        self.matches.retain(|one| starts(one, &self.stem));
        self.at = (self.matches.iter())
            .position(|one| *one == name)
            .unwrap_or(0);
        Some(self.shown())
    }

    /// Enter sends the line once completed: it needs nothing more.
    pub fn sends(&self) -> bool {
        match self.kind {
            Kind::Command => complete_alone(self.name()),
            Kind::Target(target) => target == Target::TradePartner,
            Kind::At => false,
            Kind::GroupSub => group_alone(self.name()),
            Kind::GroupName(_) => true,
        }
    }
}

#[cfg(test)]
mod tests;
