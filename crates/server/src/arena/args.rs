//! The arena's command line (`cargo xtask arena ...`):
//!
//! - `list`: the scenes.
//! - `play <scene or category> [seed=1] [bouts=1] [net=<weights file>]
//!   [colony=<weights file>] [boss=<tier>] [kind=] [count=] [skill=40]
//!   [out=]`: runs scenes with the
//!   hand-written scores (or a net, and for hives a colony net), writing
//!   replays. With `boss=`, the first mob tested in each is a boss; `kind=`
//!   and `count=` change the first group's (to weigh a dark gate's guards),
//!   and `skill=` how skilled the players are, in percent.
//! - `train <category> [generations=20] [population=16] [bouts=1] [seed=1]
//!   [threads=] [out=]`: trains a brain, writing it, a log and replays.
//!
//! `out` is where things are written, `target/arena` unless given.

use std::path::{Path, PathBuf};

use shared::creature::CreatureKind;
use shared::item::Quality;

use super::brain::Brain;
use super::genome::Genome;
use super::outputs::write_replays;
use super::scenario::{self, Scenario};
use super::train::{Training, train};
use super::trial::try_brain;
use crate::entities::arena_view::{BrainFile, Net, colony_net_fits};

/// Runs the arena with the command line's words after the program's name.
pub fn run(args: &[String]) -> Result<(), String> {
    let (words, options) = split(args);
    let out = PathBuf::from(option(&options, "out").unwrap_or("target/arena"));
    match words.as_slice() {
        ["list"] | [] => {
            list();
            Ok(())
        }
        ["play", what] => {
            let (brain, mut scenes) = scenes_of(what)?;
            let boss = option(&options, "boss").map(tier_named).transpose()?;
            let skill = number(&options, "skill", u64::from(super::kit::SKILL))? as u32;
            for scene in &mut scenes {
                (scene.boss, scene.skill) = (boss, skill);
            }
            change_first(&mut scenes, &options)?;
            let seed = number(&options, "seed", 1)?;
            let bouts = number(&options, "bouts", 1)?;
            let seeds: Vec<u64> = (0..bouts).map(|n| seed + n).collect();
            let genome = genome_of(&options)?;
            let trial = try_brain(brain, genome.as_ref(), &scenes, &seeds, true)?;
            write_replays(&out.join("play").join(what), &trial)
        }
        ["train", what] => {
            let brain = Brain::named(what).ok_or(format!("no category called {what}"))?;
            let threads = std::thread::available_parallelism().map_or(2, |n| n.get() / 2);
            let how = Training {
                brain,
                generations: number(&options, "generations", 20)? as u32,
                population: number(&options, "population", 16)? as usize,
                bouts: number(&options, "bouts", 1)? as usize,
                seed: number(&options, "seed", 1)?,
                threads: number(&options, "threads", threads.clamp(1, 8) as u64)? as usize,
            };
            train(how, &out)
        }
        _ => Err(
            "usage: list | play <scene or category> | train <category> (key=value options)".into(),
        ),
    }
}

/// Words, and `key=value` options.
fn split(args: &[String]) -> (Vec<&str>, Vec<(&str, &str)>) {
    let options = args.iter().filter_map(|arg| arg.split_once('=')).collect();
    let words = args
        .iter()
        .filter(|arg| !arg.contains('='))
        .map(String::as_str)
        .collect();
    (words, options)
}

fn option<'a>(options: &[(&str, &'a str)], key: &str) -> Option<&'a str> {
    options
        .iter()
        .find(|(name, _)| *name == key)
        .map(|(_, value)| *value)
}

fn number(options: &[(&str, &str)], key: &str, default: u64) -> Result<u64, String> {
    option(options, key).map_or(Ok(default), |value| {
        value
            .parse()
            .map_err(|_| format!("{key}={value} isn't a whole number"))
    })
}

/// Has the first group of each scene be of `kind=`, `count=` of them.
fn change_first(scenes: &mut [Scenario], options: &[(&str, &str)]) -> Result<(), String> {
    let named = |name: &str| {
        let is = |kind: &CreatureKind| format!("{kind:?}").eq_ignore_ascii_case(name);
        (CreatureKind::ALL.into_iter().find(is)).ok_or(format!("no kind called {name}"))
    };
    let kind = option(options, "kind").map(named).transpose()?;
    for group in scenes.iter_mut().filter_map(|scene| scene.mobs.first_mut()) {
        group.kind = kind.unwrap_or(group.kind);
        group.count = number(options, "count", group.count as u64)? as usize;
    }
    Ok(())
}

/// A boss's tier by its name.
fn tier_named(name: &str) -> Result<Quality, String> {
    let named = |tier: &Quality| format!("{tier:?}").eq_ignore_ascii_case(name);
    (Quality::ALL.into_iter().find(named)).ok_or(format!("no tier called {name}"))
}

/// A scene by name, or every scene of a category.
fn scenes_of(what: &str) -> Result<(Brain, Vec<Scenario>), String> {
    if let Some(brain) = Brain::named(what) {
        return Ok((brain, scenario::of(brain)));
    }
    let scene = scenario::named(what).ok_or(format!("no scene or category called {what}"))?;
    Ok((scene.brain, vec![scene]))
}

/// The nets `net=` and `colony=` name, as a genome: none given, none (a
/// colony net alone keeps the members' hand-written scores, a zero net).
fn genome_of(options: &[(&str, &str)]) -> Result<Option<Genome>, String> {
    let read = |key: &str, fits: fn(&Net) -> bool| {
        option(options, key)
            .map(|path| read_net(Path::new(path), fits))
            .transpose()
    };
    let (net, colony) = (read("net", Net::fits)?, read("colony", colony_net_fits)?);
    if net.is_none() && colony.is_none() {
        return Ok(None);
    }
    let net = net.unwrap_or_else(Net::zero);
    Ok(Some(Genome { net, colony }))
}

fn read_net(path: &Path, fits: fn(&Net) -> bool) -> Result<Net, String> {
    let text =
        std::fs::read_to_string(path).map_err(|error| format!("{}: {error}", path.display()))?;
    let file: BrainFile =
        ron::from_str(&text).map_err(|error| format!("{}: {error}", path.display()))?;
    file.net
        .filter(fits)
        .ok_or(format!("{} holds no net that fits", path.display()))
}

fn list() {
    for scene in scenario::all() {
        let mobs: Vec<String> = (scene.mobs.iter())
            .map(|group| {
                format!(
                    "{:?}×{}{}",
                    group.kind,
                    group.count,
                    if group.tested { "*" } else { "" }
                )
            })
            .collect();
        let bots: Vec<&str> = scene.bots.iter().map(|style| style.name()).collect();
        let fair = if scene.fair { "fair" } else { "" };
        println!(
            "{:<20} {:<9} {} against {} {fair}",
            scene.name,
            scene.brain.name(),
            mobs.join(", "),
            bots.join(", ")
        );
    }
    println!("(* the mobs whose brain is tested)");
}
