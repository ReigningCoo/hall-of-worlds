//! Which of the project's crates each crate is built from, from cargo.

use super::binaries::FEATURES;
use super::surroundings;
use serde_json::Value;
use std::collections::{HashMap, HashSet};
use std::env;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Each of the project's crates by its folder, with the folders of those it
/// uses directly.
#[derive(Debug, PartialEq)]
pub(crate) struct Workspace(HashMap<PathBuf, Vec<PathBuf>>);

impl Workspace {
    /// Asks cargo, or says why its answer can't be used.
    pub(crate) fn read(root: &Path) -> Result<Self, String> {
        let cargo = env::var("CARGO").unwrap_or_else(|_| "cargo".into());
        let compiler = surroundings::compiler(root).ok_or("rustc didn't say its version")?;
        let platform = platform(&compiler).ok_or("rustc didn't say its platform")?;
        let output = Command::new(cargo)
            .args(["metadata", "--format-version", "1", "--offline"])
            .args(["--features", FEATURES])
            // The crates only other platforms use may never have been
            // downloaded here.
            .args(["--filter-platform", platform])
            .current_dir(root)
            .output()
            .map_err(|error| format!("cargo metadata: {error}"))?;
        if !output.status.success() {
            let said = String::from_utf8_lossy(&output.stderr);
            return Err(format!("cargo metadata failed: {}", said.trim()));
        }
        Self::parse(&String::from_utf8_lossy(&output.stdout), root)
    }

    pub(crate) fn parse(metadata: &str, root: &Path) -> Result<Self, String> {
        let metadata: Value =
            serde_json::from_str(metadata).map_err(|error| format!("cargo metadata: {error}"))?;
        let unread = || "cargo metadata isn't laid out as expected".to_owned();
        let nodes = metadata["resolve"]["nodes"].as_array().ok_or_else(unread)?;
        for node in nodes {
            let features = node["features"].as_array().ok_or_else(unread)?;
            if features.iter().any(uses_docs) {
                return Err("Bevy keeps doc comments (`reflect_documentation`)".into());
            }
        }
        let mut crates = HashMap::new();
        for package in metadata["packages"].as_array().ok_or_else(unread)? {
            // Those from a registry can't change without `Cargo.lock` doing so.
            if !package["source"].is_null() {
                continue;
            }
            let manifest = Path::new(package["manifest_path"].as_str().ok_or_else(unread)?);
            let folder = manifest.parent().ok_or_else(unread)?;
            if !folder.starts_with(root) {
                return Err(format!("{} is outside the project", folder.display()));
            }
            let uses = package["dependencies"].as_array().ok_or_else(unread)?;
            let uses = uses.iter().filter_map(|used| used["path"].as_str());
            crates.insert(folder.to_path_buf(), uses.map(PathBuf::from).collect());
        }
        Ok(Self(crates))
    }

    /// The crate in `folder` and all it uses, and all those use, in order;
    /// `None` if any isn't one of the project's.
    pub(crate) fn built_from(&self, folder: &Path) -> Option<Vec<PathBuf>> {
        let mut found = HashSet::new();
        let mut waiting = vec![folder.to_path_buf()];
        while let Some(folder) = waiting.pop() {
            let uses = self.0.get(&folder)?;
            if found.insert(folder) {
                waiting.extend(uses.iter().cloned());
            }
        }
        let mut found: Vec<PathBuf> = found.into_iter().collect();
        found.sort();
        Some(found)
    }
}

/// The platform in what `rustc -vV` says.
fn platform(compiler: &str) -> Option<&str> {
    let mut lines = compiler.lines();
    lines.find_map(|line| line.strip_prefix("host: "))
}

/// Bevy's features that put doc comments in the program.
fn uses_docs(feature: &Value) -> bool {
    feature == "reflect_documentation" || feature == "documentation"
}

#[cfg(test)]
mod tests;
