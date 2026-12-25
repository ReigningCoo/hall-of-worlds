//! What the arena writes: a log (printed too), a trained net as a weights
//! file like the server's own (`entities/brain/data/`), and replays with a
//! summary of every bout.

use std::fmt::Write as _;
use std::fs;
use std::io::Write as _;
use std::path::{Path, PathBuf};

use super::brain::Brain;
use super::genome::Genome;
use super::measure::measure;
use super::replay::replay;
use super::trial::Trial;
use crate::entities::arena_view::{BrainFile, Net};

/// A log of training, printed and written to `<out>/<brain>/log.txt`.
pub(super) struct Log(fs::File);

impl Log {
    pub(super) fn new(out: &Path, brain: Brain) -> Result<Self, String> {
        let folder = out.join(brain.name());
        fs::create_dir_all(&folder).map_err(|error| format!("{}: {error}", folder.display()))?;
        let path = folder.join("log.txt");
        let file =
            fs::File::create(&path).map_err(|error| format!("{}: {error}", path.display()))?;
        Ok(Self(file))
    }

    pub(super) fn line(&mut self, line: &str) -> Result<(), String> {
        println!("{line}");
        writeln!(self.0, "{line}").map_err(|error| error.to_string())
    }
}

/// Writes `genome` as `<out>/<brain>/<brain>.ron` (and a hive's colony net
/// as `colony.ron` beside it), ready to copy over the server's built-in files.
pub(super) fn write_brain(out: &Path, brain: Brain, genome: &Genome) -> Result<PathBuf, String> {
    let folder = out.join(brain.name());
    if let Some(colony) = &genome.colony {
        write_net(&folder.join("colony.ron"), colony)?;
    }
    write_net(&folder.join(format!("{}.ron", brain.name())), &genome.net)
}

/// Writes `net` as a weights file at `path`.
fn write_net(path: &Path, net: &Net) -> Result<PathBuf, String> {
    let file = BrainFile {
        net: Some(net.clone()),
    };
    let text = ron::to_string(&file).map_err(|error| error.to_string())?;
    fs::write(path, text + "\n").map_err(|error| format!("{}: {error}", path.display()))?;
    println!("wrote {}", path.display());
    Ok(path.to_path_buf())
}

/// Writes each bout of `trial` as `<folder>/<scene>-<seed>.txt` and their
/// scores as `<folder>/summary.txt`, printing the summary.
pub(super) fn write_replays(folder: &Path, trial: &Trial) -> Result<(), String> {
    let replays = folder.join("replays");
    fs::create_dir_all(&replays).map_err(|error| format!("{}: {error}", replays.display()))?;
    let mut summary = format!("fitness {}\n", trial.fitness);
    for (score, bout) in &trial.bouts {
        let name = format!("{}-{}.txt", bout.scenario.name, bout.seed);
        let path = replays.join(&name);
        fs::write(&path, replay(bout, score))
            .map_err(|error| format!("{}: {error}", path.display()))?;
        let _ = writeln!(
            summary,
            "{:<20} {:>20} {:<14} {:>5.1} s  bots hurt {:>3}%  score {:>4} (nature {}, challenge {}, readable {}, penalty {})",
            bout.scenario.name,
            bout.seed,
            bout.ended.name(),
            bout.frames.len() as f32 / 20.0,
            measure(bout).bot_harm / 10,
            score.total,
            score.nature,
            score.challenge,
            score.readable,
            score.penalty,
        );
    }
    print!("{summary}");
    println!("replays in {}", replays.display());
    let path = folder.join("summary.txt");
    fs::write(&path, summary).map_err(|error| format!("{}: {error}", path.display()))
}
