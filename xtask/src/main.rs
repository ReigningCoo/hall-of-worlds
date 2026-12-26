//! Project helper commands, run with `cargo xtask <task>`.
//!
//! Plain Rust instead of shell scripts so the same commands work on Windows,
//! macOS, Linux and in CI without installing anything extra.

mod android_lint;
mod api;
mod app_icon;
mod arena;
mod compress_web;
mod dockerfiles;
mod fight;
mod icons;
mod latest;
mod package;
mod package_android;
mod package_ios;
mod package_macos;
mod scenario;
mod shapes;
mod sizes;
mod target_dir;
mod test_cache;
mod textures;
mod untested;
mod upload_ios;
mod usage;
mod web_deltas;
mod webgl;
mod wiki;

use std::env;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

use usage::USAGE;

/// A named cargo command: what `lint` and `test` are made of.
type Check = (&'static str, &'static [&'static str]);

const LINTS: &[Check] = &[
    ("Formatting", &["fmt", "--all", "--check"]),
    (
        "Lint (native)",
        &[
            "clippy",
            "--workspace",
            "--all-targets",
            "--",
            "-D",
            "warnings",
        ],
    ),
    // The debug API is only in builds that ask for it, so lint those too.
    (
        "Lint (native, debug API)",
        &[
            "clippy",
            "--workspace",
            "--all-targets",
            "--features",
            DEBUG_API,
            "--",
            "-D",
            "warnings",
        ],
    ),
    // Phones' and tablets' embedded server: without its networked side
    // (`listen`). Its tests need that side, so only the library.
    (
        "Lint (server without listen)",
        &[
            "clippy",
            "--package",
            "server",
            "--no-default-features",
            "--",
            "-D",
            "warnings",
        ],
    ),
    // Only the client (and the shared crate it uses) runs in the browser.
    (
        "Lint (web)",
        &[
            "clippy",
            "--package",
            "client",
            "--target",
            "wasm32-unknown-unknown",
            "--",
            "-D",
            "warnings",
        ],
    ),
];

/// The features that build the debug API in, for every crate that has it.
const DEBUG_API: &str = "client/debug-api,server/debug-api";

fn main() -> ExitCode {
    match env::args().nth(1).as_deref() {
        Some("test") => all_passed([
            run_checks(LINTS),
            android_lint::check(),
            test_cache::run(
                &workspace_root(),
                env::args().skip(2).any(|arg| arg == "--all"),
            ),
            sizes::check(&workspace_root()),
            untested::check(&workspace_root()),
            webgl::check(&workspace_root()),
            dockerfiles::check(&workspace_root()),
            icons::check(&workspace_root()),
            textures::check(&workspace_root()),
            shapes::check(&workspace_root()),
            no_temporary_methods(),
        ]),
        Some("lint") => all_passed([
            run_checks(LINTS),
            android_lint::check(),
            sizes::check(&workspace_root()),
            untested::check(&workspace_root()),
            webgl::check(&workspace_root()),
            dockerfiles::check(&workspace_root()),
            icons::check(&workspace_root()),
            textures::check(&workspace_root()),
        ]),
        Some("sizes") => sizes::update(&workspace_root()),
        Some("icons") => icons::make(&workspace_root()),
        Some("textures") => textures::make(&workspace_root()),
        Some("app-icon") => app_icon::make(&workspace_root()),
        Some("hooks") => hooks(),
        Some("package") => package::run(),
        Some("package-android") => package_android::run(),
        Some("package-ios") => package_ios::run(&env::args().skip(2).collect::<Vec<_>>()),
        Some("upload-ios") => upload_ios::run(),
        Some("notarize-macos") => package_macos::notarize(),
        Some("latest") => latest::run(),
        Some("compress-web") => compress_web::run(&env::args().skip(2).collect::<Vec<_>>()),
        Some("web-deltas") => web_deltas::run(&env::args().skip(2).collect::<Vec<_>>()),
        Some("api") => api::run(&env::args().skip(2).collect::<Vec<_>>()),
        Some("scenario") => {
            scenario::run(&workspace_root(), &env::args().skip(2).collect::<Vec<_>>())
        }
        Some("arena") => arena::run(&workspace_root(), &env::args().skip(2).collect::<Vec<_>>()),
        Some("fight") => fight::run(&env::args().skip(2).collect::<Vec<_>>()),
        Some("wiki") => wiki::run(&workspace_root(), &env::args().skip(2).collect::<Vec<_>>()),
        Some("shapes") => shapes::run(&workspace_root(), &env::args().skip(2).collect::<Vec<_>>()),
        _ => {
            eprintln!(
                "{USAGE}
{}
{}
{}
{}",
                api::USAGE,
                scenario::USAGE,
                shapes::USAGE,
                wiki::USAGE
            );
            ExitCode::FAILURE
        }
    }
}

/// Success only if every one succeeded.
fn all_passed(results: impl IntoIterator<Item = ExitCode>) -> ExitCode {
    let results: Vec<_> = results.into_iter().collect();
    if results.iter().all(|result| *result == ExitCode::SUCCESS) {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

/// Fails if any debug API method is still named `tmp.`: those are for trying
/// things out on a branch, and are removed or renamed before merging.
fn no_temporary_methods() -> ExitCode {
    println!("==> Temporary debug API methods");
    let found = api::temporary_methods(&workspace_root());
    if found.is_empty() {
        println!("==> None");
        return ExitCode::SUCCESS;
    }
    for place in &found {
        eprintln!("{place}");
    }
    eprintln!("==> FAILED: remove these `tmp.` methods, or rename them to keep them");
    ExitCode::FAILURE
}

/// Points git at the hooks kept in the repository (`.githooks/`). Git doesn't
/// do this by itself when cloning, so that a clone can't run code on its own.
fn hooks() -> ExitCode {
    let installed = Command::new("git")
        .args(["config", "core.hooksPath", ".githooks"])
        .current_dir(workspace_root())
        .status()
        .is_ok_and(|status| status.success());
    if installed {
        println!("==> Pre-commit hook on: each commit runs `cargo xtask lint` first");
        ExitCode::SUCCESS
    } else {
        eprintln!("==> FAILED: git config core.hooksPath .githooks");
        ExitCode::FAILURE
    }
}

/// Runs every check, even if an earlier one fails, then reports all failures.
fn run_checks<'a>(checks: impl IntoIterator<Item = &'a Check>) -> ExitCode {
    let mut failed = Vec::new();
    for (name, args) in checks {
        println!("==> {name}: cargo {}", args.join(" "));
        if !cargo(args) {
            failed.push(*name);
        }
    }

    if failed.is_empty() {
        println!("==> All checks passed");
        ExitCode::SUCCESS
    } else {
        eprintln!("==> FAILED: {}", failed.join(", "));
        ExitCode::FAILURE
    }
}

/// Copies a folder and everything in it.
fn copy_dir(from: &Path, to: &Path) -> io::Result<()> {
    fs::create_dir_all(to)?;
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        let target = to.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copy_dir(&entry.path(), &target)?;
        } else {
            fs::copy(entry.path(), target)?;
        }
    }
    Ok(())
}

/// The workspace folder (this crate's parent).
fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("xtask is inside the workspace")
        .to_path_buf()
}

/// Runs cargo (the same one that launched us) and returns whether it succeeded.
fn cargo(args: &[&str]) -> bool {
    let cargo = env::var("CARGO").unwrap_or_else(|_| "cargo".into());
    Command::new(cargo)
        .args(args)
        .status()
        .is_ok_and(|status| status.success())
}
