//! What crates' build scripts did, for a program's token key: what each told
//! cargo, and the files it said it read. One that reads anything it doesn't
//! say can't be trusted, so then there is no key.

use super::built::ScriptRun;
use super::snapshot::hash_of;
use super::surroundings::add;
use std::fs;
use std::path::Path;

/// Adds the build scripts of the crates in `folders`, which each have one.
pub(crate) fn add_all(
    runs: &[ScriptRun],
    folders: &[&Path],
    text: &mut String,
) -> Result<(), String> {
    for folder in folders {
        // A crate's id has its folder as a URL, then `#` and its version.
        let url = format!("/{}#", folder.to_string_lossy().replace('\\', "/"));
        let url = url.replace("//", "/");
        let mut of_crate = runs.iter().filter(|run| run.package.contains(&url));
        let (Some(run), None) = (of_crate.next(), of_crate.next()) else {
            return Err(format!("no one build script ran for {}", folder.display()));
        };
        // Cargo keeps what it said beside the folder for what it made.
        let said = run.out_dir.with_file_name("run").join("stdout");
        let said =
            fs::read_to_string(&said).map_err(|error| format!("{}: {error}", said.display()))?;
        add_said(&said, folder, text)?;
    }
    Ok(())
}

/// Adds what one build script said.
fn add_said(said: &str, folder: &Path, text: &mut String) -> Result<(), String> {
    let said: Vec<&str> = said
        .lines()
        .filter(|line| line.starts_with("cargo:"))
        .collect();
    add(text, "build script", &said.join("\n"));
    let mut names_files = false;
    for line in said {
        let line = line.trim_start_matches("cargo:").trim_start_matches(':');
        if let Some(file) = line.strip_prefix("rerun-if-changed=") {
            names_files = true;
            let hash = hash_of(&folder.join(file));
            add(
                text,
                file,
                &hash.ok_or("a build script's file can't be read")?,
            );
        } else if line.starts_with("rerun-if-env-changed=") {
            return Err("a build script reads variables".into());
        }
    }
    // Saying none means it may have read any file of its crate.
    names_files
        .then_some(())
        .ok_or_else(|| "a build script doesn't say what it reads".into())
}

#[cfg(test)]
#[path = "build_script_tests.rs"]
mod tests;
