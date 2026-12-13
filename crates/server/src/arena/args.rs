//! The arena's command line (`cargo xtask arena ...`):
//!
//! - `list`: the scenes.
//! - `play <scene or category> [seed=1] [bouts=1] [net=<weights file>] [out=]`:
//!   runs scenes with the hand-written scores (or a net), writing replays.
//! - `train <category> [generations=20] [population=16] [bouts=1] [seed=1]
//!   [threads=] [out=]`: trains a brain, writing it, a log and replays.
//!
//! `out` is where things are written, `target/arena` unless given.

use std::path::{Path, PathBuf};

use super::brain::Brain;
use super::outputs::write_replays;
use super::scenario::{self, Scenario};
use super::train::{Training, train};
use super::trial::try_brain;
use crate::entities::arena_view::{BrainFile, Net};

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
            let (brain, scenes) = scenes_of(what)?;
            let seed = number(&options, "seed", 1)?;
            let bouts = number(&options, "bouts", 1)?;
            let seeds: Vec<u64> = (0..bouts).map(|n| seed + n).collect();
            let net = option(&options, "net")
                .map(|path| read_net(Path::new(path)))
                .transpose()?;
            let trial = try_brain(brain, net.as_ref(), &scenes, &seeds, true)?;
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

/// A scene by name, or every scene of a category.
fn scenes_of(what: &str) -> Result<(Brain, Vec<Scenario>), String> {
    if let Some(brain) = Brain::named(what) {
        return Ok((brain, scenario::of(brain)));
    }
    let scene = scenario::named(what).ok_or(format!("no scene or category called {what}"))?;
    Ok((scene.brain, vec![scene]))
}

fn read_net(path: &Path) -> Result<Net, String> {
    let text =
        std::fs::read_to_string(path).map_err(|error| format!("{}: {error}", path.display()))?;
    let file: BrainFile =
        ron::from_str(&text).map_err(|error| format!("{}: {error}", path.display()))?;
    file.net
        .filter(Net::fits)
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
