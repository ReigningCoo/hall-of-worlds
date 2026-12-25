//! What chat holds for the session: its tabs (Global, the group's once
//! opened, then one per conversation told), each with its last lines, who last told the player
//! something, the lines the player sent, and whether the box was given the
//! keyboard by a key.

use std::collections::VecDeque;

use bevy::prelude::*;
use shared::chat::Where;

use super::complete::Completion;

/// How many lines a tab keeps.
pub(super) const LINES_KEPT: usize = 500;
/// How many lines sent are kept to step back through.
pub(super) const SENT_KEPT: usize = 50;

/// What kind of line it is, as it is written.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Kind {
    /// "name: words".
    Said,
    /// "* name words".
    Me,
    /// The server's or this client's own: after a gold `*** SYSTEM ***`.
    System,
    /// "name: words" to the player's group, in the group's colour.
    Group,
}

/// One line as it is kept: its words already worded for a system line.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Line {
    pub kind: Kind,
    /// Who said it (for the player's own tells, the player); empty for system
    /// lines.
    pub name: String,
    /// Their staff mark's name, if shown.
    pub mark: Option<String>,
    pub place: Where,
    pub text: String,
    /// When it arrived, in seconds since 1970 by this computer's clock.
    pub at: u64,
}

impl Line {
    /// A line of the client's own (help, a command not known).
    pub fn system(text: String, at: u64) -> Self {
        Self {
            kind: Kind::System,
            name: String::new(),
            mark: None,
            place: Where::Same,
            text,
            at,
        }
    }
}

/// A tab: Global, the player's group, or a conversation with one player,
/// by their name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum TabKey {
    Global,
    Group,
    Tell(String),
}

#[derive(Clone, Debug)]
pub(super) struct Tab {
    pub key: TabKey,
    pub lines: VecDeque<Line>,
    /// Lines ever added, so what is drawn can add only the new ones.
    pub added: u64,
    /// A line came while another tab was chosen.
    pub unread: bool,
}

impl Tab {
    fn new(key: TabKey) -> Self {
        Self {
            key,
            lines: VecDeque::new(),
            added: 0,
            unread: false,
        }
    }
}

#[derive(Resource, Debug)]
pub(super) struct Chat {
    /// Global first, always there.
    pub tabs: Vec<Tab>,
    pub chosen: usize,
    /// The player's character's name, from `Welcome`.
    pub own_name: Option<String>,
    /// Who last told the player something, for `/r`.
    pub last_teller: Option<String>,
    /// The lines sent, the latest last.
    pub sent: Vec<String>,
    /// Which of `sent` Up and Down are on, if any.
    pub stepping: Option<usize>,
    /// The box was given the keyboard by Enter or `/`: it lets it go again
    /// once a line is sent.
    pub by_key: bool,
    /// The tabs' names or marks changed.
    pub tabs_changed: bool,
    /// Tab's suggestion, while it shows in the box.
    pub completion: Option<Completion>,
}

impl Default for Chat {
    fn default() -> Self {
        Self {
            tabs: vec![Tab::new(TabKey::Global)],
            chosen: 0,
            own_name: None,
            last_teller: None,
            sent: Vec::new(),
            stepping: None,
            by_key: false,
            tabs_changed: true,
            completion: None,
        }
    }
}

impl Chat {
    /// The tab of a conversation with `name`, made if there is none yet.
    pub fn tell_tab(&mut self, name: &str) -> usize {
        let key = shared::name::key(name);
        let found = self.tabs.iter().position(|tab| match &tab.key {
            TabKey::Tell(other) => shared::name::key(other) == key,
            TabKey::Global | TabKey::Group => false,
        });
        found.unwrap_or_else(|| {
            self.tabs.push(Tab::new(TabKey::Tell(name.to_owned())));
            self.tabs_changed = true;
            self.tabs.len() - 1
        })
    }

    /// The Group tab, made if there is none yet (after Global).
    pub fn group_tab(&mut self) -> usize {
        let found = self.tabs.iter().position(|tab| tab.key == TabKey::Group);
        found.unwrap_or_else(|| {
            self.tabs.insert(1, Tab::new(TabKey::Group));
            if self.chosen >= 1 {
                self.chosen += 1;
            }
            self.tabs_changed = true;
            1
        })
    }

    /// Whether the chosen tab is the group's.
    pub fn on_group(&self) -> bool {
        self.tabs[self.chosen].key == TabKey::Group
    }

    /// Chooses a tab, which is read now.
    pub fn choose(&mut self, index: usize) {
        let index = index.min(self.tabs.len() - 1);
        if self.chosen != index || self.tabs[index].unread {
            self.tabs_changed = true;
        }
        self.chosen = index;
        self.tabs[index].unread = false;
    }

    /// Closes a conversation's tab (never Global), choosing the one before.
    pub fn close(&mut self, index: usize) {
        if index == 0 || index >= self.tabs.len() {
            return;
        }
        self.tabs.remove(index);
        if self.chosen >= index {
            self.chosen -= 1;
        }
        self.tabs_changed = true;
        // Shown now, so read.
        self.choose(self.chosen);
    }

    /// Adds a line to a tab, marking it unread if another is chosen.
    pub fn add(&mut self, index: usize, line: Line) {
        let tab = &mut self.tabs[index];
        tab.lines.push_back(line);
        tab.added += 1;
        while tab.lines.len() > LINES_KEPT {
            tab.lines.pop_front();
        }
        if index != self.chosen && !tab.unread {
            tab.unread = true;
            self.tabs_changed = true;
        }
    }

    /// The name of the chosen tab's conversation, if it is one.
    pub fn told(&self) -> Option<&str> {
        match &self.tabs[self.chosen].key {
            TabKey::Tell(name) => Some(name),
            TabKey::Global | TabKey::Group => None,
        }
    }

    /// Keeps a line sent, for Up and Down.
    pub fn keep_sent(&mut self, line: &str) {
        if self.sent.last().map(String::as_str) != Some(line) {
            self.sent.push(line.to_owned());
        }
        if self.sent.len() > SENT_KEPT {
            self.sent.remove(0);
        }
        self.stepping = None;
    }

    /// Up (`back`) or Down through the lines sent: the line to show, `""`
    /// past the latest.
    pub fn step(&mut self, back: bool) -> Option<String> {
        let last = self.sent.len().checked_sub(1)?;
        self.stepping = match (self.stepping, back) {
            (None, true) => Some(last),
            (None, false) => return None,
            (Some(at), true) => Some(at.saturating_sub(1)),
            (Some(at), false) if at < last => Some(at + 1),
            (Some(_), false) => None,
        };
        Some(
            self.stepping
                .map_or(String::new(), |at| self.sent[at].clone()),
        )
    }
}
