//! The client built as a static library for one of iOS's targets.

use std::env;
use std::io::{BufRead, BufReader};
use std::path::Path;
use std::process::{Command, Stdio};

use super::DEPLOYMENT_TARGET;
use super::files::copy;

/// What the game needs from the system, if rustc's own list can't be read
/// (cargo had nothing to build, so printed nothing).
const FALLBACK_LIBS: &str = "-framework Foundation -framework UIKit -framework Metal \
     -framework QuartzCore -framework CoreGraphics -framework CoreFoundation \
     -framework AudioToolbox -framework CoreAudio -framework AVFoundation \
     -framework GameController -framework Security -framework SystemConfiguration \
     -lobjc -liconv -lSystem -lc -lm";

/// Builds the client as a static library for `triple` and copies it into
/// `into`, returning the system libraries and frameworks rustc says it needs
/// (`--print native-static-libs`), echoing cargo's output as it goes.
pub(super) fn library(triple: &str, target: &Path, into: &Path) -> Result<String, String> {
    let args = [
        "rustc",
        "--package",
        "client",
        "--lib",
        "--release",
        "--locked",
        "--target",
        triple,
        "--crate-type",
        "staticlib",
        "--",
        "--print",
        "native-static-libs",
    ];
    println!("==> Library: cargo {}", args.join(" "));
    let cargo = env::var("CARGO").unwrap_or_else(|_| "cargo".into());
    let mut child = Command::new(cargo)
        .args(args)
        .env("IPHONEOS_DEPLOYMENT_TARGET", DEPLOYMENT_TARGET)
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("can't start cargo: {e}"))?;
    let mut libs = None;
    if let Some(stderr) = child.stderr.take() {
        for line in BufReader::new(stderr).lines().map_while(Result::ok) {
            eprintln!("{line}");
            if let Some(found) = plain(&line).split("native-static-libs:").nth(1) {
                libs = Some(found.trim().to_string());
            }
        }
    }
    let built = child.wait().is_ok_and(|status| status.success());
    if !built {
        return Err(format!("the client library didn't build for {triple}"));
    }
    let library = target.join(triple).join("release").join("libclient.a");
    copy(&library, &into.join("libclient.a"))?;
    Ok(libs.unwrap_or_else(|| {
        println!("==> rustc printed no native libraries: linking the usual ones");
        FALLBACK_LIBS.to_string()
    }))
}

/// A line of cargo's output without its colours: in CI cargo colours its
/// notes, and an escape code left on the last library (`-lm\x1b[0m`) makes
/// the linker look for a library that isn't there.
fn plain(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let mut chars = line.chars();
    while let Some(c) = chars.next() {
        if c == '\x1b' {
            // An escape code runs to its first letter (`m` for colours).
            for end in chars.by_ref() {
                if end.is_ascii_alphabetic() {
                    break;
                }
            }
        } else {
            out.push(c);
        }
    }
    out
}
