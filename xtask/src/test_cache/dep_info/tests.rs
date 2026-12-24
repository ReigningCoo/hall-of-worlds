use super::{inside, parse};
use std::path::{Path, PathBuf};

const LIST: &str = "\
target/a-1.d: crates/a/src/lib.rs crates/a/src/../../../docs/my\\ page.md

target/a-1.exe: crates/a/src/lib.rs crates/a/src/../../../docs/my\\ page.md

crates/a/src/lib.rs:
crates/a/src/../../../docs/my\\ page.md:

# env-dep:CARGO_PKG_VERSION=0.1.0
# env-dep:UNSET
";

#[test]
fn every_file_and_variable_is_listed() {
    let info = parse(LIST, Path::new("")).unwrap();
    let files = ["crates/a/src/lib.rs", "docs/my page.md"];
    assert_eq!(info.files, files.map(PathBuf::from));
    assert_eq!(info.variables, ["CARGO_PKG_VERSION=0.1.0", "UNSET"]);
}

#[test]
fn a_list_not_as_expected_isnt_used() {
    let without = |line: &str| LIST.replacen(line, "", 1);
    for (what, text) in [
        ("empty", String::new()),
        ("a file's own line gone", without("crates/a/src/lib.rs:\n")),
        (
            "a file missing from what was built",
            without("crates/a/src/lib.rs "),
        ),
        ("a new kind of note", format!("{LIST}# checksum:1 a.rs\n")),
        ("something else", format!("{LIST}what is this\n")),
        (
            "a file outside",
            LIST.replace("../../../docs", "../../../../docs"),
        ),
    ] {
        assert_ne!(text, LIST, "{what}");
        assert_eq!(parse(&text, Path::new("")), None, "{what}");
    }
}

#[test]
fn whole_paths_are_only_taken_from_inside_the_project() {
    let root = std::env::temp_dir().join("game");
    let whole = |path: &str| root.join(path).display().to_string();
    assert_eq!(inside(&root, &whole("a/b.rs")), Some("a/b.rs".into()));
    assert_eq!(inside(&root, "a/./c/../b.rs"), Some("a/b.rs".into()));
    let beside = root.with_file_name("other").join("b.rs");
    assert_eq!(inside(&root, &beside.display().to_string()), None);
}
