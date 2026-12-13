//! Training a category's brain by evolution: a population of nets, each
//! generation all tried from the same new seeds, the best two kept, the rest
//! children of tournament winners, crossed and mutated. Writes the best net
//! as a weights file, a log of every generation and the best's replays.

use std::path::Path;

use shared::rng::{Rng, Seed};

use super::brain::Brain;
use super::genome::{cross, mutate, random_net};
use super::outputs::{Log, write_brain, write_replays};
use super::scenario;
use super::trial::{Trial, try_brain};
use crate::entities::arena_view::Net;

/// How training goes.
#[derive(Clone, Copy, Debug)]
pub(super) struct Training {
    pub brain: Brain,
    pub generations: u32,
    pub population: usize,
    /// Bouts of each scene a net is tried in, every generation.
    pub bouts: usize,
    pub seed: u64,
    pub threads: usize,
}

/// The best this many are kept as they are.
const ELITE: usize = 2;
/// Parents are the best of this many picked at random.
const TOURNAMENT: usize = 3;

/// Trains `how.brain`, writing into `out`.
pub(super) fn train(how: Training, out: &Path) -> Result<(), String> {
    let scenes = scenario::of(how.brain);
    let mut rng: Rng = Seed::new(how.seed).derive("train").rng();
    let mut log = Log::new(out, how.brain)?;
    let seeds = |generation: u32| -> Vec<u64> {
        let seed = Seed::new(how.seed).derive("bouts");
        (0..how.bouts)
            .map(|n| seed.at(&[i64::from(generation), n as i64]))
            .collect()
    };
    let baseline = try_brain(how.brain, None, &scenes, &seeds(0), false)?;
    log.line(&format!(
        "hand-written scores: fitness {}",
        baseline.fitness
    ))?;
    let mut nets: Vec<Net> = (0..how.population).map(|_| random_net(&mut rng)).collect();
    let mut best: Option<(u32, Net)> = None;
    for generation in 0..how.generations {
        let round = seeds(generation);
        let fits = try_all(how, &nets, &scenes, &round)?;
        let mut ranked: Vec<(u32, Net)> = fits.into_iter().zip(nets).collect();
        ranked.sort_by_key(|(fit, _)| std::cmp::Reverse(*fit));
        let mean = ranked.iter().map(|(fit, _)| fit).sum::<u32>() / ranked.len().max(1) as u32;
        log.line(&format!(
            "generation {generation}: best {} mean {mean}",
            ranked[0].0
        ))?;
        if best.as_ref().is_none_or(|(fit, _)| ranked[0].0 > *fit) {
            best = Some(ranked[0].clone());
        }
        nets = next_generation(&ranked, how.population, &mut rng);
    }
    let Some((fitness, net)) = best else {
        return Err("no generations were run".into());
    };
    write_brain(out, how.brain, &net)?;
    let watch = try_brain(
        how.brain,
        Some(&net),
        &scenes,
        &seeds(how.generations),
        true,
    )?;
    log.line(&format!(
        "best: fitness {fitness}, {} on fresh seeds",
        watch.fitness
    ))?;
    write_replays(&out.join(how.brain.name()), &watch)
}

/// Every net's fitness, tried on `threads` threads at once.
fn try_all(
    how: Training,
    nets: &[Net],
    scenes: &[scenario::Scenario],
    seeds: &[u64],
) -> Result<Vec<u32>, String> {
    let chunk = nets.len().div_ceil(how.threads.max(1)).max(1);
    std::thread::scope(|scope| {
        let handles: Vec<_> = (nets.chunks(chunk))
            .map(|part| {
                scope.spawn(move || {
                    (part.iter())
                        .map(|net| try_brain(how.brain, Some(net), scenes, seeds, false))
                        .map(|trial| trial.map(|Trial { fitness, .. }| fitness))
                        .collect::<Result<Vec<_>, _>>()
                })
            })
            .collect();
        let mut fits = Vec::new();
        for handle in handles {
            fits.extend(handle.join().map_err(|_| "a training thread failed")??);
        }
        Ok(fits)
    })
}

/// The next generation from `ranked` (best first).
fn next_generation(ranked: &[(u32, Net)], size: usize, rng: &mut Rng) -> Vec<Net> {
    let pick = |rng: &mut Rng| -> &Net {
        let n = (0..TOURNAMENT)
            .map(|_| (rng.next_u64() % ranked.len() as u64) as usize)
            .min();
        &ranked[n.unwrap_or(0)].1
    };
    let mut next: Vec<Net> = ranked
        .iter()
        .take(ELITE)
        .map(|(_, net)| net.clone())
        .collect();
    while next.len() < size {
        let (one, other) = (pick(rng).clone(), pick(rng).clone());
        next.push(mutate(&cross(&one, &other, rng), rng));
    }
    next
}
