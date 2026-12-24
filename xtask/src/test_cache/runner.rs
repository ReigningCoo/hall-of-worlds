//! Running the test programs that aren't already known to pass.

use super::binaries::TestBinary;
use super::key;
use super::store::Cache;
use super::token_key::{TokenKey, TokenKeys};
use std::path::Path;
use std::process::Command;
use std::time::Instant;

/// Runs programs, or skips them by what the cache says of their two keys.
pub(crate) struct Runner<'a> {
    root: &'a Path,
    cache: Cache,
    /// What makes the second key; `None` with the cache off.
    tokens: Option<TokenKeys<'a>>,
}

impl<'a> Runner<'a> {
    pub(crate) fn new(root: &'a Path, cache: Cache, tokens: Option<TokenKeys<'a>>) -> Self {
        Self {
            root,
            cache,
            tokens,
        }
    }

    /// Whether the program's tests pass, or are known to.
    pub(crate) fn passes(&mut self, binary: &TestBinary) -> bool {
        let name = binary.name();
        // Worked out before running, so the keys are of what was tested.
        let on = self.cache.is_on();
        let key = on.then(|| key::of(self.root, binary)).flatten();
        if key.as_ref().is_some_and(|key| self.cache.has(key)) {
            println!("==> skipped {name} (unchanged since it passed)");
            // Only a build changes the second key without the first.
            if self.tokens.as_ref().is_some_and(TokenKeys::any_compiled) {
                let token = self.token_key(binary);
                self.record(binary, None, token);
            }
            return true;
        }
        let token = self.token_key(binary);
        let known = |key: &String| self.cache.has(key);
        let mut only = None;
        if let Some(token) = token.as_ref().filter(|token| known(&token.all)) {
            match &token.reading {
                Some((reading, tests)) if !known(reading) => only = Some(tests.tests),
                _ => {
                    println!("==> skipped {name} (only comments or layout changed)");
                    return true;
                }
            }
        }
        match only {
            Some(tests) => println!("==> Running {name}, only the tests reading sources: {tests}"),
            None => println!("==> Running {name}"),
        }
        if only.is_some_and(|tests| !has_tests(binary, tests)) {
            eprintln!(
                "==> No tests found: put right SOURCE_TESTS in xtask's test_cache/readers.rs"
            );
            return false;
        }
        if !run(binary, only) {
            return false;
        }
        self.record(binary, key.as_ref(), token);
        true
    }

    /// Notes that the program with these keys passed; the second only if the
    /// program is still the one that was built.
    fn record(&mut self, binary: &TestBinary, key: Option<&String>, token: Option<TokenKey>) {
        let as_built = |tokens: &TokenKeys| tokens.is_as_built(binary);
        let token = token.filter(|_| self.tokens.as_ref().is_some_and(as_built));
        let token = token.map(|token| [Some(token.all), token.reading.map(|(key, _)| key)]);
        for key in key
            .cloned()
            .into_iter()
            .chain(token.into_iter().flatten().flatten())
        {
            if !self.cache.has(&key) {
                self.cache.record(&key);
            }
        }
    }

    /// The program's second key, saying why if it can't have one.
    fn token_key(&mut self, binary: &TestBinary) -> Option<TokenKey> {
        let tokens = self.tokens.as_mut()?;
        // Its tests read the project's own files in too many ways to follow,
        // and take a few seconds.
        if binary.package_dir == self.root.join("xtask") {
            return None;
        }
        let started = Instant::now();
        match tokens.of(binary) {
            Ok(key) => {
                let took = started.elapsed().as_secs_f64();
                println!("==> {}: sources read in {took:.1} s", binary.name());
                Some(key)
            }
            Err(why) => {
                println!("==> {}: going by the program alone: {why}", binary.name());
                None
            }
        }
    }
}

/// Runs a test binary as `cargo test` would: from its package's folder, with
/// `CARGO_MANIFEST_DIR` set as cargo sets it. Only the tests with `only` in
/// their names, if given.
fn command(binary: &TestBinary, only: Option<&str>) -> Command {
    let mut command = Command::new(&binary.path);
    command
        .args(only)
        .current_dir(&binary.package_dir)
        .env("CARGO_MANIFEST_DIR", &binary.package_dir);
    command
}

fn run(binary: &TestBinary, only: Option<&str>) -> bool {
    let status = command(binary, only).status();
    status.is_ok_and(|status| status.success())
}

/// Whether the program has any test with `only` in its name.
fn has_tests(binary: &TestBinary, only: &str) -> bool {
    let listed = command(binary, Some(only)).arg("--list").output();
    listed.is_ok_and(|output| String::from_utf8_lossy(&output.stdout).contains(": test"))
}
