//! The last cues and what became of each, for testing without ears (the
//! debug API's `client.sounds`) and the debug menu's Sound Cues panel.

use std::collections::VecDeque;

use bevy::prelude::*;
use serde::Serialize;

use crate::common::SoundChannel;

/// How many cues are remembered.
const KEPT: usize = 50;

/// What became of a cue.
#[derive(Serialize, Clone, Copy, Debug, PartialEq, Eq)]
pub enum CueOutcome {
    /// It is playing.
    Played,
    /// Nothing in the banks for it or any parent key.
    Unmapped,
    /// Its channel (or all sound) is off or muted.
    Silent,
    /// Too far away to hear.
    TooFar,
    /// Too many of it, or of everything, playing already.
    Limited,
}

/// One cue as it was asked and resolved.
#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct CueRecord {
    pub key: String,
    /// The bank key it resolved to (itself or a parent).
    pub resolved: Option<String>,
    /// The variant chosen.
    pub file: Option<String>,
    pub channel: Option<SoundChannel>,
    /// Where it was made, in cells.
    pub at: Option<[f32; 3]>,
    /// The linear gain it played at (0 if it didn't).
    pub gain: f32,
    pub outcome: CueOutcome,
}

/// The last `KEPT` cues, oldest first.
#[derive(Resource, Default, Debug)]
pub struct SoundLog(pub VecDeque<CueRecord>);

impl SoundLog {
    /// Keeps a record, forgetting the oldest beyond `KEPT`, and logs it at
    /// `debug`.
    pub(super) fn keep(&mut self, record: CueRecord) {
        debug!(
            "Sound cue {} → {:?} {:?} ({:?}, gain {:.2})",
            record.key, record.resolved, record.file, record.outcome, record.gain
        );
        if self.0.len() == KEPT {
            self.0.pop_front();
        }
        self.0.push_back(record);
    }
}
