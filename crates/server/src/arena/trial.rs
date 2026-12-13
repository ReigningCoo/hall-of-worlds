//! Trying one brain: every scene of its category from the same seeds, scored,
//! the fitness their average total (less a little when it did the same thing
//! in every bout of a scene).

use super::bout::{Bout, run_bout};
use super::brain::Brain;
use super::fitness::{Score, score};
use super::scenario::Scenario;
use crate::entities::arena_view::Net;

/// Doing exactly the same in every bout of a scene costs this much.
const SAME_EVERY_TIME: u32 = 200;

/// What trying a brain came to.
pub(super) struct Trial {
    pub fitness: u32,
    /// Every bout's score and the bout (its frames only if kept).
    pub bouts: Vec<(Score, Bout)>,
}

/// Runs every scene in `scenes` from each of `seeds` with `net` thinking
/// for `brain` (none: the hand-written scores), keeping the bouts' frames
/// for replays if `keep`.
pub(super) fn try_brain(
    brain: Brain,
    net: Option<&Net>,
    scenes: &[Scenario],
    seeds: &[u64],
    keep: bool,
) -> Result<Trial, String> {
    let mut bouts = Vec::new();
    let mut sum = 0;
    for scene in scenes {
        let mut doing = Vec::new();
        let mut scene_sum = 0;
        for &seed in seeds {
            let mut bout = run_bout(scene, seed, brain.with(net.cloned()))?;
            let (score, tally) = score(&bout);
            if !keep {
                bout.frames = Vec::new();
            }
            scene_sum += score.total;
            doing.push(tally.doing);
            bouts.push((score, bout));
        }
        let all_same = doing.len() > 1 && doing.windows(2).all(|pair| pair[0] == pair[1]);
        let mean = scene_sum / seeds.len().max(1) as u32;
        sum += match all_same {
            true => mean.saturating_sub(SAME_EVERY_TIME),
            false => mean,
        };
    }
    Ok(Trial {
        fitness: sum / scenes.len().max(1) as u32,
        bouts,
    })
}
