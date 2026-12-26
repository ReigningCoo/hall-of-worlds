//! A test binary's key: a hash of the program and of the files its tests read
//! while running. The same key means the same results.

use super::binaries::TestBinary;
use super::link_fields;
use std::fs;
use std::path::Path;
use web_delta::{hex, sha256};

/// The files each crate's tests read while they run, from the workspace
/// root (files a test takes in with `include_str!` are built into the binary,
/// so they need nothing here). **A test that starts reading another file or
/// folder must have it added here**, or a change to it won't rerun the test.
/// A crate missing from this list is never skipped.
const RUN_TIME_DATA: &[(&str, &[&str])] = &[
    // The abilities, entities, dungeon_map theme and skills_page icons tests;
    // sfx/hooks_tests.rs scans the client's sources for sound keys.
    (
        "crates/client",
        &["crates/client/assets", "crates/client/src"],
    ),
    // environment/tests.rs scans the server's sources for variable names.
    // The Saved Areas folder is the server's to read, tests included.
    ("crates/server", &["crates/server/src", "dev_areas"]),
    ("crates/shared", &[]),
    ("crates/web_delta", &[]),
    (
        "xtask",
        &[
            "Dockerfile",
            "Dockerfile.github",
            "scenarios",
            // wiki/tests.rs compares the pages and pictures made from the game's data.
            "docs/herbs",
            "docs/assets/herbs",
            "docs/fruit",
            "docs/assets/fruit",
            "docs/vegetables",
            "docs/assets/vegetables",
            "docs/fungi",
            "docs/assets/fungi",
            "docs/assets/flour",
            "docs/logs.md",
            "docs/assets/logs",
            "docs/weapons",
            "docs/assets/weapons",
            "docs/blunt-weapons",
            "docs/assets/blunt-weapons",
            "docs/shields",
            "docs/assets/shields",
            "docs/ranged-weapons",
            "docs/assets/ranged-weapons",
            // app_icon/tests.rs compares the icon with the art it is made from.
            "tools/art/icon",
            "crates/client/assets/app_icon",
        ],
    ),
];

/// The binary's key, or `None` if its crate isn't in `RUN_TIME_DATA` or the
/// binary can't be read (then it always runs).
pub(crate) fn of(root: &Path, binary: &TestBinary) -> Option<String> {
    let (_, data) = run_time_data(root, binary)?;
    let program = link_fields::left_out(fs::read(&binary.path).ok()?);
    Some(key(&program, root, data))
}

/// The binary's crate and the files its tests read, if it is listed.
pub(crate) fn run_time_data(
    root: &Path,
    binary: &TestBinary,
) -> Option<(&'static str, &'static [&'static str])> {
    let package = binary.package_dir.strip_prefix(root).ok()?;
    let package = package.to_string_lossy().replace('\\', "/");
    RUN_TIME_DATA
        .iter()
        .find(|(name, _)| *name == package)
        .copied()
}

/// Hashes the program (without its link fields), then every data file by its path and contents.
pub(crate) fn key(program: &[u8], root: &Path, data: &[&'static str]) -> String {
    let mut summary = format!("program {}\n", hex(&sha256(program)));
    summary.push_str(&hash_files(root, data.iter().copied()));
    hex(&sha256(summary.as_bytes()))
}

/// A line for every file in these places, with its path and its hash.
pub(crate) fn hash_files(root: &Path, data: impl Iterator<Item = &'static str>) -> String {
    let mut summary = String::new();
    for path in data {
        add_files(&mut summary, root, &root.join(path));
    }
    summary
}

/// Adds a line per file (in a folder, every file in it, in name order).
fn add_files(summary: &mut String, root: &Path, path: &Path) {
    let name = path.strip_prefix(root).unwrap_or(path).to_string_lossy();
    let name = name.replace('\\', "/");
    if path.is_dir() {
        let mut entries: Vec<_> = fs::read_dir(path)
            .into_iter()
            .flatten()
            .flatten()
            .map(|entry| entry.path())
            .collect();
        entries.sort();
        for entry in entries {
            add_files(summary, root, &entry);
        }
    } else {
        let hash = fs::read(path).map(|bytes| hex(&sha256(&bytes)));
        let hash = hash.unwrap_or_else(|_| "missing".into());
        summary.push_str(&format!("{name} {hash}\n"));
    }
}
