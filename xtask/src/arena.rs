//! `cargo xtask arena ...`: the headless arena and trainer for mobs' brains
//! (the server's `arena` module), built optimised and run with the words
//! given, writing into `arena/` in cargo's target folder unless `out=` says.

use std::path::Path;
use std::process::{Command, ExitCode};

use crate::target_dir::target_dir;

pub fn run(root: &Path, args: &[String]) -> ExitCode {
    let mut words: Vec<String> = args.to_vec();
    if !words.iter().any(|word| word.starts_with("out=")) {
        words.push(format!("out={}", target_dir(root).join("arena").display()));
    }
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".into());
    let status = Command::new(cargo)
        .args([
            "run",
            "--release",
            "-p",
            "server",
            "--bin",
            "hall-of-worlds-arena",
            "--",
        ])
        .args(&words)
        .current_dir(root)
        .status();
    match status {
        Ok(status) if status.success() => ExitCode::SUCCESS,
        Ok(_) => ExitCode::FAILURE,
        Err(error) => {
            eprintln!("cargo couldn't be run: {error}");
            ExitCode::FAILURE
        }
    }
}
