//! What decides a program besides its sources: the compiler, the versions of
//! everything used, cargo's settings and the environment.

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Read as they are, from the workspace root.
const FILES: &[&str] = &["Cargo.toml", "Cargo.lock", "rust-toolchain.toml"];

/// Variables that cargo, the compiler or a C compiler reads, or the game does
/// while its tests run, by how their names start.
const VARIABLES: &[&str] = &[
    "AR",
    "CARGO",
    "CC",
    "CFLAGS",
    "CXX",
    "HOST_",
    "HOW_",
    "LOG_LEVEL",
    "RUST",
    "TARGET_",
];

/// All of it as text, or why it can't be told.
pub(crate) fn describe(root: &Path) -> Result<String, String> {
    let mut text = String::new();
    for name in FILES {
        let file = root.join(name);
        let inside = fs::read_to_string(&file).map_err(|error| format!("{name}: {error}"))?;
        add(&mut text, name, &inside);
    }
    for file in settings(root) {
        let name = file.display().to_string();
        let inside = fs::read_to_string(&file).map_err(|error| format!("{name}: {error}"))?;
        // Settings can take in more files, which aren't followed here.
        if inside
            .lines()
            .any(|line| line.trim_start().starts_with("include"))
        {
            return Err(format!("{name} includes other files"));
        }
        add(&mut text, &name, &inside);
    }
    add(
        &mut text,
        "compiler",
        &compiler(root).ok_or("rustc didn't say its version")?,
    );
    let mut variables: Vec<_> = env::vars_os()
        .map(|(name, value)| (name.to_string_lossy().to_uppercase(), value))
        .filter(|(name, _)| VARIABLES.iter().any(|start| name.starts_with(start)))
        .collect();
    variables.sort();
    for (name, value) in variables {
        add(&mut text, &name, &format!("{value:?}"));
    }
    Ok(text)
}

/// Adds one thing, with its length so that nothing can run into the next.
pub(crate) fn add(text: &mut String, name: &str, value: &str) {
    text.push_str(&format!("{name} {}\n{value}\n", value.len()));
}

/// Cargo's settings files that there are: the project's, those of the folders
/// it is in, and the user's.
fn settings(root: &Path) -> Vec<PathBuf> {
    let home = env::var_os("CARGO_HOME").map(PathBuf::from);
    let home = home.or_else(|| Some(env::home_dir()?.join(".cargo")));
    root.ancestors()
        .map(|folder| folder.join(".cargo"))
        .chain(home)
        .flat_map(|folder| [folder.join("config.toml"), folder.join("config")])
        .filter(|file| file.exists())
        .collect()
}

/// What the compiler says of itself, the platform it runs on (`host: `) too.
pub(crate) fn compiler(root: &Path) -> Option<String> {
    let rustc = env::var_os("RUSTC").unwrap_or_else(|| "rustc".into());
    let output = Command::new(rustc)
        .arg("-vV")
        .current_dir(root)
        .output()
        .ok()?;
    let said = output.status.success();
    said.then(|| String::from_utf8_lossy(&output.stdout).into_owned())
}

#[cfg(test)]
#[path = "surroundings_tests.rs"]
mod tests;
