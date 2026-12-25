//! The audit log: one line for every role given, taken or run out, in
//! `audit.log` in the data folder (never rewritten, only added to). Accounts
//! are named by id only.

use std::fs::OpenOptions;
use std::io::Write;
use std::path::PathBuf;

use bevy::log::{error, info};
use shared::chat::clean;

use super::stamp::log_stamp;

/// The longest a line may be, in characters, without its time.
const LONGEST_LINE: usize = 1000;

/// The longest a reason may be, in characters.
const LONGEST_REASON: usize = 200;

/// A reason as kept and written down: on one line, and not too long.
pub(crate) fn reason(given: &str) -> String {
    clean(given).chars().take(LONGEST_REASON).collect()
}

#[derive(Default)]
pub(super) struct Audit {
    /// The log's file, or `None` to keep lines in `lines` (tests).
    pub path: Option<PathBuf>,
    pub lines: Vec<String>,
}

impl Audit {
    /// Adds what happened as one line, whatever is in it.
    pub fn record(&mut self, now: u64, what: &str) {
        let what: String = clean(what).chars().take(LONGEST_LINE).collect();
        info!("Roles: {what}");
        let line = format!("{} {what}", log_stamp(now));
        let Some(path) = &self.path else {
            self.lines.push(line);
            return;
        };
        let written = OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)
            .and_then(|mut file| writeln!(file, "{line}"));
        if let Err(problem) = written {
            error!("Can't add to {}: {problem} ({line})", path.display());
        }
    }
}
