//! Chat between players, for both sides: what a typed line asks for
//! (`parse`), the limits on a line, how fast lines may come (`ChatRate`), what
//! the client sends (`ChatAsk`) and what it is told (`ChatLine`, its speaker's
//! `Where`, the server's own `SystemLine`s worded in `chat.ftl`).
//!
//! The client parses to open tabs and answer unknown commands itself; the
//! server checks everything it is sent again.

mod command;
mod group_command;
mod line;
mod names;
mod rate;
mod system;
mod text;

pub use command::{Command, parse};
pub use group_command::GroupCommand;
pub use line::{ChatAsk, ChatKind, ChatLine, Where};
pub use names::{
    COMMANDS, GROUP_SUBCOMMANDS, Target, complete_alone, group_alone, group_target, target_of,
};
pub use rate::{ChatRate, RATE_LINES, RATE_SECONDS};
pub use system::SystemLine;
pub use text::{MAX_CHAT, clean, fits, length, swap_items, turns_text};

#[cfg(test)]
mod tests;
