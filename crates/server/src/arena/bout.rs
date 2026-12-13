//! One bout: a scene set out and run tick by tick until it ends, the bots
//! deciding before each tick from what they see, every tick kept as a frame.

use shared::id::Id;
use shared::rng::Seed;

use super::field::Field;
use super::frame::Frame;
use super::outcome::{Ended, ended};
use super::scenario::Scenario;
use super::sides::{SetOut, set_out};
use crate::entities::arena_view::{Brains, mob_views};

/// A bout run: its scene and seed, the field, its frames and how it ended.
pub(super) struct Bout {
    pub scenario: Scenario,
    pub seed: u64,
    pub field: Field,
    /// The field's cells, a row each: walkable or not, for replays.
    pub ground: Vec<Vec<bool>>,
    pub tested: Vec<Id>,
    pub frames: Vec<Frame>,
    pub ended: Ended,
}

/// Runs `scenario` from `seed` with its mobs thinking with `brains`.
pub(super) fn run_bout(scenario: &Scenario, seed: u64, brains: Brains) -> Result<Bout, String> {
    let SetOut {
        mut server,
        mut bots,
        place,
        field,
        tested,
    } = set_out(scenario, Seed::new(seed), brains)?;
    let level = (server.clients()[0].visit.as_ref())
        .map(|visit| visit.cells().clone())
        .ok_or("the first bot isn't on the field")?;
    let ground = ground_of(&level, field);
    let mut frames: Vec<Frame> = Vec::new();
    let mut ticks = 0;
    loop {
        let tick = server.world().action_clock.ticks();
        let frame = Frame {
            tick,
            mobs: mob_views(server.world(), place, tick),
            bots: (server.clients().iter())
                .map(|bot| bot.arena_view(tick))
                .collect(),
        };
        if let Some(how) = ended(scenario, &tested, &frame, ticks) {
            frames.push(frame);
            return Ok(Bout {
                scenario: scenario.clone(),
                seed,
                field,
                ground,
                tested,
                frames,
                ended: how,
            });
        }
        let mut taken: Vec<(i64, i64)> = frame.mobs.iter().map(|mob| mob.position).collect();
        taken.extend(frame.bot_cells());
        for (n, bot) in bots.iter_mut().enumerate() {
            for message in bot.decide(&frame.bots[n], &frame.mobs, &level, &taken) {
                server.say(n, &message);
            }
        }
        frames.push(frame);
        server.tick();
        ticks += 1;
    }
}

/// Which of `field`'s cells can be walked on, row by row.
fn ground_of(level: &shared::dungeon::Level, field: Field) -> Vec<Vec<bool>> {
    (field.y..field.y + field.side)
        .map(|y| {
            (field.x..field.x + field.side)
                .map(|x| level.is_walkable(x, y))
                .collect()
        })
        .collect()
}

#[cfg(test)]
mod tests;
