//! Programs and libraries whose `Cargo.toml` says they have no tests
//! (`test = false`) or no doc tests, examples in comments (`doctest = false`):
//! the tests are built without them, so one written there would never run, and
//! nothing would say so. This fails if there is one.

mod doc_tests;
mod program_tests;
#[cfg(test)]
mod tests;

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

/// Something cargo builds, and what of its is never run.
#[derive(Debug, PartialEq)]
struct Untested {
    /// Its first source file (`main.rs` or `lib.rs`).
    source: PathBuf,
    tests: bool,
    doc_tests: bool,
}

/// Fails if anything left out of the tests has a test.
pub fn check(root: &Path) -> ExitCode {
    println!("==> No tests where none are run (`test = false`, `doctest = false`)");
    let problems = match metadata(root).as_deref().and_then(untested) {
        Some(untested) => untested.iter().flat_map(problems).collect(),
        None => vec!["cargo metadata couldn't be read".to_owned()],
    };
    if problems.is_empty() {
        println!("==> None");
        return ExitCode::SUCCESS;
    }
    for problem in &problems {
        eprintln!("{problem}");
    }
    eprintln!("==> FAILED: move these into the library's tests, or let Cargo.toml run them");
    ExitCode::FAILURE
}

fn metadata(root: &Path) -> Option<String> {
    let cargo = env::var("CARGO").unwrap_or_else(|_| "cargo".into());
    let output = Command::new(cargo)
        .args(["metadata", "--format-version", "1", "--no-deps"])
        .current_dir(root)
        .output()
        .ok()?;
    let found = output.status.success();
    found.then(|| String::from_utf8_lossy(&output.stdout).into_owned())
}

/// What `cargo metadata` lists with tests or doc tests off: build scripts
/// never have either, and only libraries can have doc tests.
fn untested(metadata: &str) -> Option<Vec<Untested>> {
    let metadata: serde_json::Value = serde_json::from_str(metadata).ok()?;
    let mut found = Vec::new();
    for package in metadata["packages"].as_array()? {
        for target in package["targets"].as_array()? {
            let is = |kind: &str| {
                let kinds = target["kind"].as_array();
                kinds.is_some_and(|kinds| kinds.iter().any(|one| one == kind))
            };
            if is("custom-build") {
                continue;
            }
            let tests = !target["test"].as_bool()?;
            let doc_tests = is("lib") && !target["doctest"].as_bool()?;
            if tests || doc_tests {
                found.push(Untested {
                    source: PathBuf::from(target["src_path"].as_str()?),
                    tests,
                    doc_tests,
                });
            }
        }
    }
    Some(found)
}

/// Every test found in it, each as its place and what is wrong.
fn problems(untested: &Untested) -> Vec<String> {
    let mut problems = Vec::new();
    if untested.tests {
        look(&untested.source, program_tests::find, &mut problems);
    }
    if untested.doc_tests {
        let folder = untested.source.parent().unwrap_or(&untested.source);
        look(folder, doc_tests::find, &mut problems);
    }
    problems
}

/// Looks through a file, or every Rust file in a folder.
fn look(path: &Path, find: fn(&str) -> Vec<(usize, String)>, problems: &mut Vec<String>) {
    if path.is_dir() {
        let entries = fs::read_dir(path).into_iter().flatten().flatten();
        let mut entries: Vec<_> = entries.map(|entry| entry.path()).collect();
        entries.sort();
        for entry in entries {
            if entry.is_dir() || entry.extension().is_some_and(|kind| kind == "rs") {
                look(&entry, find, problems);
            }
        }
        return;
    }
    match fs::read_to_string(path) {
        Ok(text) => problems.extend(
            find(&text)
                .into_iter()
                .map(|(line, what)| format!("{}:{line}: {what}", path.display())),
        ),
        Err(error) => problems.push(format!("{}: {error}", path.display())),
    }
}
