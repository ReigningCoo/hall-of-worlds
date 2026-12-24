//! What cargo said it built, one message a line: each crate's libraries, build
//! scripts and test programs, and how each was built.

use serde_json::Value;
use std::path::{Path, PathBuf};

/// One thing cargo built for a crate, or found already built.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Artifact {
    /// The crate's folder (where its `Cargo.toml` is).
    pub(crate) package_dir: PathBuf,
    /// The file itself. Its name has cargo's hash of the features, profile,
    /// compiler and versions of everything it uses.
    pub(crate) file: PathBuf,
    /// Its first source file (`lib.rs`, `build.rs`).
    pub(crate) source: PathBuf,
    /// A program with the crate's tests.
    pub(crate) is_tests: bool,
    /// A program without them, that nothing else uses.
    pub(crate) is_program: bool,
    /// A crate's `build.rs`, which runs while it is built.
    pub(crate) is_build_script: bool,
    /// Already built, so not compiled this time.
    pub(crate) fresh: bool,
    /// Its features and profile, as cargo wrote them.
    pub(crate) how: String,
}

/// Where one crate's build script put what it made.
#[derive(Debug, PartialEq)]
pub(crate) struct ScriptRun {
    /// The crate's id: its folder as a URL, then `#` and its version.
    pub(crate) package: String,
    pub(crate) out_dir: PathBuf,
}

/// Everything built or run for crates in `root`, from cargo's messages.
pub(crate) fn parse(messages: &str, root: &Path) -> (Vec<Artifact>, Vec<ScriptRun>) {
    let (mut artifacts, mut scripts) = (Vec::new(), Vec::new());
    for line in messages.lines() {
        let Ok(message) = serde_json::from_str::<Value>(line) else {
            continue;
        };
        if message["reason"] == "compiler-artifact" {
            artifacts
                .extend(artifact(&message).filter(|built| built.package_dir.starts_with(root)));
        } else if message["reason"] == "build-script-executed" {
            scripts.extend(script(&message));
        }
    }
    (artifacts, scripts)
}

fn artifact(message: &Value) -> Option<Artifact> {
    let manifest = Path::new(message["manifest_path"].as_str()?);
    let file = message["filenames"].as_array()?.first()?.as_str()?;
    let kinds = message["target"]["kind"].as_array()?;
    let is_tests = message["profile"]["test"] == true;
    Some(Artifact {
        package_dir: manifest.parent()?.to_path_buf(),
        file: PathBuf::from(file),
        source: PathBuf::from(message["target"]["src_path"].as_str()?),
        is_tests,
        is_program: !is_tests && kinds.iter().any(|kind| kind == "bin"),
        is_build_script: kinds.iter().any(|kind| kind == "custom-build"),
        fresh: message["fresh"].as_bool()?,
        how: format!("{} {}", message["features"], message["profile"]),
    })
}

fn script(message: &Value) -> Option<ScriptRun> {
    let package = message["package_id"].as_str()?;
    package.starts_with("path+").then_some(())?;
    Some(ScriptRun {
        package: package.to_owned(),
        out_dir: PathBuf::from(message["out_dir"].as_str()?),
    })
}

impl Artifact {
    /// The `.d` file the compiler wrote beside it.
    pub(crate) fn dep_info(&self) -> Option<PathBuf> {
        let kind = self.file.extension().unwrap_or_default();
        let name = self.file.file_stem()?.to_str()?;
        let name = if kind == "rlib" || kind == "rmeta" {
            name.strip_prefix("lib")?
        } else {
            name
        };
        Some(self.file.with_file_name(format!("{name}.d")))
    }
}
