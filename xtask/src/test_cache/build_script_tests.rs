use super::add_all;
use crate::test_cache::built::ScriptRun;
use std::fs;
use std::path::{Path, PathBuf};

/// A crate whose build script said this, and its run.
fn crate_with(test: &str, said: &str) -> (PathBuf, ScriptRun) {
    let id = std::process::id();
    let root = std::env::temp_dir().join(format!("xtask-build-script-{test}-{id}"));
    let _ = fs::remove_dir_all(&root);
    let folder = root.join("client");
    fs::create_dir_all(&folder).unwrap();
    fs::create_dir_all(root.join("run")).unwrap();
    fs::write(folder.join("icon"), "a picture").unwrap();
    fs::write(root.join("run/stdout"), said).unwrap();
    let url = folder.display().to_string().replace('\\', "/");
    let run = ScriptRun {
        package: format!("path+file:///{}#0.1.0", url.trim_start_matches('/')),
        out_dir: root.join("out"),
    };
    (folder, run)
}

fn text(folder: &Path, run: ScriptRun) -> Result<String, String> {
    let mut text = String::new();
    add_all(&[run], &[folder], &mut text).map(|()| text)
}

#[test]
fn what_it_said_and_read_is_in_the_key() {
    let said = "cargo:rerun-if-changed=icon\ncargo::rustc-cfg=desktop\nchatter 1\n";
    let (folder, run) = crate_with("said", said);
    let again = || ScriptRun {
        package: run.package.clone(),
        out_dir: run.out_dir.clone(),
    };
    let before = text(&folder, again()).unwrap();
    let stdout = run.out_dir.with_file_name("run").join("stdout");

    fs::write(&stdout, said.replace("chatter 1", "chatter 2")).unwrap();
    assert_eq!(text(&folder, again()).unwrap(), before, "not for cargo");
    fs::write(&stdout, said.replace("desktop", "mobile")).unwrap();
    assert_ne!(text(&folder, again()).unwrap(), before, "a setting");
    fs::write(&stdout, said).unwrap();
    fs::write(folder.join("icon"), "another picture").unwrap();
    assert_ne!(text(&folder, again()).unwrap(), before, "a file it read");
}

#[test]
fn one_that_may_read_more_than_it_says_gives_no_key() {
    for (test, said) in [
        ("silent", "cargo::rustc-cfg=desktop\n"),
        (
            "variable",
            "cargo:rerun-if-changed=icon\ncargo::rerun-if-env-changed=A\n",
        ),
        ("missing", "cargo::rerun-if-changed=gone\n"),
    ] {
        let (folder, run) = crate_with(test, said);
        assert!(text(&folder, run).is_err(), "{test}");
    }
    let (folder, _) = crate_with("none", "");
    assert!(add_all(&[], &[&folder], &mut String::new()).is_err());
}
