//! `cargo xtask test`'s test step, skipping test binaries that already passed.
//!
//! Rust builds all of a crate's tests into one program, its test binary. If
//! that file is the same as one that passed before (byte for byte, but for the
//! few that change on every link: `link_fields`), and the files its tests read
//! while running are too, running it again gives the same result, so it is
//! skipped. Cargo rebuilds a binary whenever its code (or anything it depends
//! on) changes, so an unchanged file means unchanged code.
//!
//! A comment changes the file too, as programs hold line numbers. So each has
//! a second key, made from its sources without comments or layout
//! (`token_key`), and is skipped if it passed with either.
//!
//! The cache is for local development only: with `--all`, or whenever `CI` is
//! set (GitHub Actions sets it), every binary runs.

mod attributes;
mod binaries;
mod build_script;
mod built;
mod compiled;
mod dep_info;
mod key;
mod link_fields;
mod parallel;
mod readers;
mod runner;
mod snapshot;
mod sources;
mod store;
mod surroundings;
mod token_key;
mod tokens;
mod workspace;

#[cfg(test)]
mod link_fields_tests;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod token_key_tests;

use crate::target_dir::target_dir;
use binaries::{Built, TestBinary};
use runner::Runner;
use snapshot::Snapshot;
use std::env;
use std::fs::File;
use std::path::Path;
use std::process::ExitCode;
use std::time::{Instant, SystemTime};
use store::Cache;
use token_key::TokenKeys;

/// Builds every test binary, then runs those not already known to pass.
pub(crate) fn run(root: &Path, all: bool) -> ExitCode {
    let cache = match off_reason(all, env::var_os("CI").is_some()) {
        Some(reason) => {
            println!("==> Running every test binary: {reason}");
            Cache::off()
        }
        None => Cache::load(&target_dir(root)),
    };
    // Before building, so it is known what the compiler read.
    let before = cache.is_on().then(|| Snapshot::take(root));

    println!("==> Tests: cargo {}", binaries::BUILD.join(" "));
    let started = Instant::now();
    let Some((built, before)) = build(root, before) else {
        eprintln!("==> FAILED: Tests (building)");
        return ExitCode::FAILURE;
    };
    println!(
        "==> Tests built in {:.1} s",
        started.elapsed().as_secs_f64()
    );

    let started = Instant::now();
    let tokens = before.map(|before| TokenKeys::new(root, &built, before));
    let mut runner = Runner::new(root, cache, tokens);
    let failed: Vec<String> = built
        .binaries
        .iter()
        .filter(|binary| !runner.passes(binary))
        .map(TestBinary::name)
        .collect();
    println!("==> Tests ran in {:.1} s", started.elapsed().as_secs_f64());

    if failed.is_empty() {
        println!("==> All tests passed");
        ExitCode::SUCCESS
    } else {
        eprintln!("==> FAILED: Tests ({})", failed.join(", "));
        ExitCode::FAILURE
    }
}

/// Builds the test binaries, noting what they were compiled from if the cache
/// is on (`before`: the sources as they are now). `None` if that failed.
fn build(root: &Path, before: Option<Snapshot>) -> Option<(Built, Option<Snapshot>)> {
    let built = binaries::build(root)?;
    let Some(before) = before else {
        return Some((built, None));
    };
    let mut tokens = TokenKeys::new(root, &built, before);
    tokens.note_compiled();
    let again = tokens.to_build_again();
    let before = tokens.before;
    if again.is_empty() {
        return Some((built, Some(before)));
    }
    // Cargo compiles again what has a source with a newer date.
    println!("==> Building again what `cargo xtask` itself built, to know its sources");
    for source in again {
        let file = File::options().append(true).open(source);
        let _ = file.and_then(|file| file.set_modified(SystemTime::now()));
    }
    let built = binaries::build(root)?;
    let mut tokens = TokenKeys::new(root, &built, before);
    tokens.note_compiled();
    let before = tokens.before;
    Some((built, Some(before)))
}

/// Why the cache is not used this time, if it isn't: `--all` was asked for,
/// or this is CI, which must always run everything (the owner's decision).
fn off_reason(all: bool, ci: bool) -> Option<&'static str> {
    if ci {
        Some("CI is set, and CI always runs every test")
    } else if all {
        Some("--all ignores the cache of tests that passed")
    } else {
        None
    }
}
