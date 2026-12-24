use super::super::tokens;
use super::{SOURCE_TESTS, depends_on_text, shares_anything};

fn found(code: &str) -> Option<String> {
    depends_on_text(&tokens::of(code).unwrap())
}

#[test]
fn anything_that_could_read_sources_or_places_is_found() {
    for code in [
        r#"fn a() { let b = Path::new(env!("CARGO_MANIFEST_DIR")).join("src"); }"#,
        r#"fn a() { fs::read_dir(env!("CARGO_MANIFEST_DIR")); }"#,
        r#"fn a() { fs::read_dir(std::env::var("CARGO_MANIFEST_DIR").unwrap()); }"#,
        r#"fn a() { Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/assets")).parent(); }"#,
        // Data in one statement says nothing of the next.
        r#"fn a() { let b = "assets"; let c = env!("CARGO_MANIFEST_DIR"); }"#,
        r#"use std::fs; fn a() { fs::read_dir("src"); }"#,
        r#"use std::fs; fn a() { fs::read_dir("."); }"#,
        r#"fn a() { b("src/lib.txt"); }"#,
        r#"fn a() { b("../shared"); }"#,
        r#"fn a() { b("../../crates/shared/src/item"); }"#,
        r#"const A: &str = include_str!("other.rs");"#,
        r#"fn a() { let path = "other.rs"; }"#,
        "fn a() { std::env::current_dir(); }",
        "fn a() { std::panic::set_hook(b); }",
        "fn a() -> u32 { line!() }",
        "fn a() -> &'static str { file!() }",
        "fn a() -> &'static str { stringify!(b  +  c) }",
        "fn a() { std::panic::Location::caller(); }",
    ] {
        assert!(found(code).is_some(), "{code}");
    }
}

#[test]
fn what_only_reads_data_is_left_alone() {
    for code in [
        r#"fn a() { let b = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/a.ron"); }"#,
        r#"fn a() { format!("{}/assets/{b}", env!("CARGO_MANIFEST_DIR")); }"#,
        r#"const A: &str = env!("CARGO_PKG_VERSION");"#,
        r#"const A: &str = include_str!("../../docs/page.md");"#,
        "#[path = \"a_tests.rs\"]\nmod tests;",
        // An attribute in the interface's markup.
        r#"fn a() { attrs.text("src"); }"#,
        "fn line() { file(1); }",
        "/// See `src/lib.rs`.\nfn a() {}",
    ] {
        assert_eq!(found(code), None, "{code}");
    }
}

#[test]
fn a_file_with_anything_public_shares_it() {
    let shares = |code| shares_anything(&tokens::of(code).unwrap());
    assert!(shares("pub(super) fn sources() {}"));
    assert!(!shares("fn sources() {} // pub"));
}

#[test]
fn each_test_module_reads_a_folder_of_its_own_crate() {
    for tests in SOURCE_TESTS {
        assert!(tests.file.starts_with(tests.package));
        assert!(tests.reads.starts_with(tests.package));
        // `src/a/b_tests.rs` holds the tests `a::b_tests::...`.
        let module = tests.tests.trim_end_matches("::").replace("::", "/");
        assert!(tests.file.ends_with(&format!("/src/{module}.rs")));
    }
}
