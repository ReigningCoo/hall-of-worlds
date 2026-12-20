//! The release programs built for both kinds of Mac and joined into
//! universal ones.

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::package_ios::files::run;

/// Apple silicon and Intel Macs.
const TARGETS: [&str; 2] = ["aarch64-apple-darwin", "x86_64-apple-darwin"];
/// The oldest macOS the game runs on, for both targets (Intel's default is
/// older than Bevy's graphics need). Keep it the same as
/// `LSMinimumSystemVersion` in `bundle.rs`.
pub(super) const MINIMUM_MACOS: &str = "11.0";

/// Builds the client and server for each target, then joins each program's
/// builds into one in `out`, which it returns.
pub(super) fn build(target: &Path, out: &Path, programs: &[&str]) -> Result<PathBuf, String> {
    let cargo = env::var("CARGO").unwrap_or_else(|_| "cargo".into());
    for triple in TARGETS {
        println!("==> Build: cargo build --release for {triple}");
        let mut build = Command::new(&cargo);
        build
            .args(["build", "--release", "--locked"])
            .args(["--package", "client", "--package", "server"])
            .args(["--target", triple])
            .env("MACOSX_DEPLOYMENT_TARGET", MINIMUM_MACOS);
        run(&mut build, "cargo build")?;
    }
    fs::create_dir_all(out).map_err(|e| e.to_string())?;
    for program in programs {
        println!("==> Universal: lipo {program}");
        let mut lipo = Command::new("lipo");
        lipo.arg("-create");
        for triple in TARGETS {
            lipo.arg(target.join(triple).join("release").join(program));
        }
        lipo.arg("-output").arg(out.join(program));
        run(&mut lipo, "lipo")?;
    }
    Ok(out.to_path_buf())
}
