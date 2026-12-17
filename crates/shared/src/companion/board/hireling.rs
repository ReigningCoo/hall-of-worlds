//! One hireling on a board: who they are, what their body is rolled from,
//! how good they are, the script they would start on and their wage.

use serde::{Deserialize, Serialize};

use super::{wage_of, with_quality};
use crate::companion::{Job, MOST_SHARE, Pay, Script};
use crate::creature::CreatureKind;
use crate::gender::Gender;
use crate::item::Quality;
use crate::mob::{Spawn, spawn_at};
use crate::rng::Seed;

/// The shares of coins a hireling may be offered, in percent: a higher share
/// for a lower wage.
pub const SHARES: [u8; 4] = [0, 10, 25, MOST_SHARE];

/// Someone looking for work. Their sheet and gear are their body's
/// (`spawn`), rolled from `seed` as their mob is once hired.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Hireling {
    /// Their place on the day's board.
    pub slot: u8,
    pub kind: CreatureKind,
    /// What they are hired to do (owner, 2026-12-17): shown with their
    /// name, their script, a fighting job's weapon, a spell job's magic.
    pub job: Job,
    /// As their body is rolled.
    pub gender: Gender,
    /// What their body is rolled from.
    pub seed: Seed,
    /// Their own name, which they are called by once hired.
    pub given: String,
    pub family: Option<String>,
    /// How good they are: every attribute raised by it (`with_quality`).
    pub quality: Quality,
    /// The script they start on: their job's.
    pub script: Script,
    /// Copper a world day with no share of coins.
    pub wage: u32,
    /// Their flavour line, `hireling-line-<n>` in `companion.ftl`.
    pub line: u8,
}

impl Hireling {
    /// Slot `slot` of a board: a person of `kind` doing `job`, their body
    /// rolled from `seed`, of `quality`, saying flavour line `line`.
    pub(super) fn new(
        slot: u8,
        (kind, job): (CreatureKind, Job),
        person: crate::story::Person,
        (seed, quality, line): (Seed, Quality, u8),
    ) -> Self {
        let body = spawn_at(seed, kind, 0, (0, 0));
        Self {
            slot,
            kind,
            job,
            gender: body.gender,
            seed,
            given: person.given,
            family: person.family,
            quality,
            script: job.script(),
            wage: wage_of(quality),
            line,
        }
    }

    /// Their body as rolled, attributes raised by their quality, and their
    /// gear with their job's: as their mob is made.
    pub fn spawn(&self) -> Spawn {
        let mut body = spawn_at(self.seed, self.kind, 0, (0, 0));
        body.attributes = with_quality(body.attributes, self.quality);
        self.job.with_gear(&mut body.gear);
        body
    }

    /// What they are paid at a share of coins (one of `SHARES`): the wage
    /// less the share's percent, at least a copper.
    pub fn pay(&self, share: u8) -> Pay {
        let share = share.min(MOST_SHARE);
        let wage = (self.wage * u32::from(100 - share) / 100).max(1);
        Pay::new(wage, share)
    }
}
