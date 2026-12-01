//! Talking at the tables: every few seconds someone else at a table of two
//! or more is speaking, facing the table, and the rest turn to them. Only
//! which way they face changes (told as `Turned`); nothing is drawn.

use super::patron::{TALK, facing};
use super::{Folk, SECOND};
use crate::entities::Population;

/// How long one speaks, in seconds.
const SPEAKING: (u64, u64) = (3, 8);

impl Folk {
    /// Gives every table whose turn has come a new speaker.
    pub(super) fn talk(&mut self, population: &mut Population, tick: u64) {
        let mut seated: Option<Vec<usize>> = None;
        for table in 0..self.next_talk.len() {
            if self.next_talk[table] > tick {
                continue;
            }
            let roll = tick + table as u64 * SECOND;
            self.next_talk[table] = self.after(TALK, roll, SPEAKING);
            let mobs = &mut population.mobs;
            let seated = seated.get_or_insert_with(|| Self::seated(mobs));
            let here: Vec<(usize, usize)> = (seated.iter())
                .filter_map(|&index| {
                    let seat = mobs[index].inn?.seated_on()?;
                    (self.seats[seat].table == table).then_some((index, seat))
                })
                .collect();
            if here.len() < 2 {
                continue;
            }
            let (speaker, seat) = here[(self.roll(TALK, roll) % here.len() as u64) as usize];
            mobs[speaker].heading = facing(self.seats[seat].facing);
            let at = mobs[speaker].spot;
            for &(listener, _) in here.iter().filter(|&&(index, _)| index != speaker) {
                mobs[listener].face(at);
            }
        }
    }
}
