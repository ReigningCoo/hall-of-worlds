use super::{Workspace, platform};
use std::path::{Path, PathBuf};

/// A project whose `a` uses `b`, which uses `c`; `d` is by itself.
const METADATA: &str = r#"{
    "resolve": {"nodes": [{"features": ["default"]}]},
    "packages": [
        {"source": null, "manifest_path": "game/a/Cargo.toml",
         "dependencies": [{"path": "game/b"}, {"name": "bevy"}]},
        {"source": null, "manifest_path": "game/b/Cargo.toml",
         "dependencies": [{"path": "game/c"}]},
        {"source": null, "manifest_path": "game/c/Cargo.toml", "dependencies": []},
        {"source": null, "manifest_path": "game/d/Cargo.toml", "dependencies": []},
        {"source": "registry", "manifest_path": "elsewhere/bevy/Cargo.toml", "dependencies": []}
    ]
}"#;

fn read(metadata: &str) -> Result<Workspace, String> {
    Workspace::parse(metadata, Path::new("game"))
}

#[test]
fn a_crate_is_built_from_all_it_uses() {
    let workspace = read(METADATA).unwrap();
    let from = |folder: &str| workspace.built_from(Path::new(folder));
    let folders = |list: &[&str]| Some(list.iter().map(PathBuf::from).collect::<Vec<_>>());
    assert_eq!(from("game/a"), folders(&["game/a", "game/b", "game/c"]));
    assert_eq!(from("game/d"), folders(&["game/d"]));
    assert_eq!(from("game/e"), None, "not a crate");
}

#[test]
fn a_project_that_isnt_as_expected_isnt_used() {
    for (what, metadata) in [
        ("not JSON", "cargo".to_owned()),
        ("no features", METADATA.replace("features", "other")),
        (
            "doc comments in use",
            METADATA.replace("default", "reflect_documentation"),
        ),
        (
            "a crate outside",
            METADATA.replace("game/c/Cargo", "other/c/Cargo"),
        ),
    ] {
        assert!(read(&metadata).is_err(), "{what}");
    }
}

#[test]
fn the_platform_is_the_compilers_host() {
    let said = "rustc 1.100.0\nbinary: rustc\nhost: x86_64-unknown-linux-gnu\nrelease: 1.100.0\n";
    assert_eq!(platform(said), Some("x86_64-unknown-linux-gnu"));
    assert_eq!(platform("rustc 1.100.0"), None);
}
