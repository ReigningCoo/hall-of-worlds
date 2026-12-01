//! The inn's staff (inn folk plan PR 2): cooks at their stations, bar staff
//! behind the counter, waiters between the tables, kitchen and bar, and
//! cleaners (PR 3, `cleaner.rs`) clearing mess and what is left lying. Each is
//! named from a household of their kind ("Mara Tull, cook"), wears their
//! job's uniform, and has their own place they always come back to. Made
//! when an instance opens, at their places; they never leave.

use shared::creature::CreatureKind;
use shared::id::Id;
use shared::inn::Post;
use shared::mob::MobTitle;
use shared::rng::Seed;
use shared::story::Household;
use std::collections::VecDeque;

use super::uniform::uniform;
use super::{Folk, InnRole, Job};
use crate::ServerWorld;
use crate::entities::{INN_NUMBERS, Mob, inn_mob_wearing};

/// How many of each (owner, 2026-11-30; tunable).
pub(super) const COOKS: usize = 3;
pub(super) const BARKEEPS: usize = 2;
pub(super) const WAITERS: usize = 4;
pub(super) const CLEANERS: usize = 2;

/// Staff are numbered from here, past any patron's number.
const STAFF_NUMBERS: u32 = INN_NUMBERS + (1 << 20);
const KIND: i64 = 20;
const NAME: i64 = 21;

/// One of the staff: what it does and where, and what it is about now.
#[derive(Debug)]
pub(super) struct Worker {
    pub(super) id: Id,
    pub(super) job: Job,
    /// Its own place, always come back to: a cook's station, a barkeep's
    /// place behind the counter, where a waiter or cleaner waits with nothing
    /// to do.
    pub(super) post: Post,
    /// A barkeep's own stretch of the counter, and the racks behind it.
    pub(super) stretch: Vec<Post>,
    pub(super) racks: Vec<Post>,
    /// Where it is going next, and what it does there, the next first.
    pub(super) stops: VecDeque<Stop>,
    /// At the first stop until then.
    pub(super) until: Option<u64>,
    /// Times it has set off for the first stop without getting there.
    pub(super) tries: u8,
    /// A waiter's order: the table it is serving, and the one it served
    /// last (never the next).
    pub(super) table: Option<usize>,
    pub(super) last_table: Option<usize>,
    /// Its number among the staff, for its rolls.
    pub(super) number: u32,
    /// Stopped by the innkeeper to talk until then (`keeper.rs`).
    pub(super) held: Option<u64>,
}

/// Somewhere to go, how long to stay there in seconds, and what is done
/// there.
#[derive(Clone, Copy, Debug)]
pub(super) struct Stop {
    pub(super) post: Post,
    pub(super) stay: (u64, u64),
    pub(super) then: Then,
}

/// What a stop is for, besides being there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Then {
    Nothing,
    /// A waiter's last stop at a table serves it.
    Serve(usize),
    /// A cleaner clears the mess and anything left lying on this cell.
    Clear((i64, i64)),
    /// A cleaner goes up the stairs for a while (`cleaner.rs`).
    GoUp,
}

impl Stop {
    pub(super) fn at(post: Post, stay: (u64, u64)) -> Self {
        Self {
            post,
            stay,
            then: Then::Nothing,
        }
    }
}

impl Folk {
    /// Makes the staff, each at their own place: cooks spread over the
    /// kitchen's hearths, the counter shared out between the bar staff,
    /// waiters just inside the kitchen and at the bar's end.
    pub(super) fn hire(&mut self, world: &ServerWorld) -> Vec<Mob> {
        let posts = self.posts.clone();
        let mut hired = Vec::new();
        let stations = &posts.stations;
        for index in 0..COOKS.min(stations.len()) {
            let post = stations[index * stations.len() / COOKS];
            hired.push(self.hire_one(world, Job::Cook, post, (Vec::new(), Vec::new())));
        }
        let bar = &posts.bar;
        let barkeeps = BARKEEPS.min(bar.len());
        for index in 0..barkeeps {
            let stretch =
                bar[index * bar.len() / barkeeps..(index + 1) * bar.len() / barkeeps].to_vec();
            let (west, east) = (stretch[0].at.0, stretch[stretch.len() - 1].at.0);
            let racks = (posts.racks.iter())
                .filter(|rack| (west..=east).contains(&rack.at.0))
                .copied()
                .collect();
            let post = stretch[stretch.len() / 2];
            hired.push(self.hire_one(world, Job::Barkeep, post, (stretch, racks)));
        }
        let waiting: Vec<Post> = posts
            .bar_end
            .iter()
            .chain(&posts.kitchen)
            .copied()
            .collect();
        for &post in waiting.iter().take(WAITERS) {
            hired.push(self.hire_one(world, Job::Waiter, post, (Vec::new(), Vec::new())));
        }
        for &post in posts.cleaners.iter().take(CLEANERS) {
            hired.push(self.hire_one(world, Job::Cleaner, post, (Vec::new(), Vec::new())));
        }
        hired
    }

    /// One of the staff at its place, facing its work: a kind rolled evenly
    /// from the playable ones with hands, named from a household of its own.
    fn hire_one(
        &mut self,
        world: &ServerWorld,
        job: Job,
        post: Post,
        (stretch, racks): (Vec<Post>, Vec<Post>),
    ) -> Mob {
        let number = self.staff.len() as u32;
        // Hands to open doors and carry plates.
        let kinds: Vec<CreatureKind> = (CreatureKind::ALL.into_iter())
            .filter(|&kind| kind.def().playable && shared::body::has_hands(kind))
            .collect();
        let kind = kinds[(self.roll(KIND, u64::from(number)) % kinds.len() as u64) as usize];
        let mut spawn = shared::mob::spawn_at(self.seed, kind, STAFF_NUMBERS + number, post.at);
        spawn.gear = Vec::new();
        spawn.coins = 0;
        let household = Household::new(kind, Seed::new(self.roll(NAME, u64::from(number))));
        let mut person = household.member(0);
        // Given names aren't gendered: the mob's own gender stands.
        person.gender = spawn.gender;
        let wearing = uniform(world, job, kind, spawn.gender);
        let mut mob = inn_mob_wearing(world, &spawn, InnRole::Staff(job), wearing);
        mob.face(shared::spot::Spot::middle_of(post.faces));
        mob.title = Some(MobTitle {
            person,
            occupation: job.occupation(),
        });
        self.staff.push(Worker {
            id: mob.id,
            job,
            post,
            stretch,
            racks,
            stops: VecDeque::new(),
            until: None,
            tries: 0,
            table: None,
            last_table: None,
            number,
            held: None,
        });
        mob
    }
}
