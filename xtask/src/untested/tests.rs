use super::{Untested, doc_tests, program_tests, untested};
use std::path::PathBuf;

/// The line numbers found.
fn lines(found: Vec<(usize, String)>) -> Vec<usize> {
    found.into_iter().map(|(line, _)| line).collect()
}

#[test]
fn what_is_left_out_is_read_from_cargo() {
    let metadata = r#"{"packages":[{"targets":[
        {"kind":["lib"],"test":true,"doctest":false,"src_path":"a/lib.rs"},
        {"kind":["bin"],"test":false,"doctest":false,"src_path":"a/main.rs"},
        {"kind":["bin"],"test":true,"doctest":false,"src_path":"b/main.rs"},
        {"kind":["lib"],"test":true,"doctest":true,"src_path":"c/lib.rs"},
        {"kind":["custom-build"],"test":false,"doctest":false,"src_path":"a/build.rs"}
    ]}]}"#;
    let one = |source: &str, tests, doc_tests| Untested {
        source: PathBuf::from(source),
        tests,
        doc_tests,
    };
    assert_eq!(
        untested(metadata).unwrap(),
        [one("a/lib.rs", false, true), one("a/main.rs", true, false)]
    );
    assert_eq!(untested("not JSON"), None);
}

#[test]
fn a_test_in_a_program_is_found() {
    let program = "//! #[test] in a comment\nfn main() {}\n\n#[test]\nfn one() {}\n\
        #[tokio::test]\n    #[cfg(test)]\nmod tests {}\n#[cfg(feature = \"latest\")]\n";
    assert_eq!(lines(program_tests::find(program)), [4, 6, 7]);
}

#[test]
fn another_file_in_a_program_is_found() {
    let program = "mod one;\npub(crate) mod two;\nmod three {}\ninclude!(\"four.rs\");\n";
    assert_eq!(lines(program_tests::find(program)), [1, 2, 4]);
}

#[test]
fn a_doc_test_is_found() {
    let library = "//! ```\n//! one();\n//! ```\n\n/// Text.\n/// ```rust,no_run\n/// two();\n\
        /// ```\nfn a() {}\n/// Text.\n///\n///     three();\nfn b() {}\n";
    assert_eq!(lines(doc_tests::find(library)), [1, 6, 12]);
}

#[test]
fn plain_text_in_comments_is_no_doc_test() {
    let library = "//! ```text\n//!\n//!      a plan\n//! ```\n/// ```ignore\n/// ```\n\
        /// - a list\n///      going on\n//// ```\n// ```\n";
    assert_eq!(lines(doc_tests::find(library)), [0; 0]);
}
