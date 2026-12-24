use super::{bytes, of};

const CODE: &str = r#"
/// How many.
#[derive(Debug, Clone)]
pub struct Count { pub number: u32 }

fn main() {
    let name = "a // b";
    assert!(1 + 2 == 3 && name != "c", "{name}");
}
"#;

fn same(one: &str, other: &str) -> bool {
    bytes(&of(one).unwrap()) == bytes(&of(other).unwrap())
}

#[test]
fn comments_and_layout_change_nothing() {
    let changes = [
        ("a comment at the top", format!("// New.\n{CODE}")),
        ("a block comment", CODE.replace("1 + 2", "1 /* one */ + 2")),
        ("a changed doc comment", CODE.replace("How many", "How few")),
        ("no doc comment", CODE.replace("/// How many.\n", "")),
        (
            "a doc comment of the file",
            format!("//! About this.\n{CODE}"),
        ),
        ("blank lines", CODE.replace("fn main", "\n\n\nfn main")),
        ("indents", CODE.replace("    ", "\t")),
        ("Windows line ends", CODE.replace('\n', "\r\n")),
        (
            "a line broken",
            CODE.replace("{ pub number", "{\n    pub number"),
        ),
    ];
    for (what, changed) in changes {
        assert_ne!(changed, CODE, "{what} changes the file");
        assert!(same(CODE, &changed), "{what}");
    }
}

#[test]
fn any_change_to_the_code_changes_the_tokens() {
    let changes = [
        ("a number", CODE.replace("== 3", "== 4")),
        ("a text", CODE.replace("a // b", "a // c")),
        ("a gap in a text", CODE.replace("a // b", "a //  b")),
        ("a name", CODE.replace("Count", "Counts")),
        ("a sign", CODE.replace("1 + 2", "1 - 2")),
        ("a derive", CODE.replace("Debug, Clone", "Debug")),
        (
            "an attribute",
            CODE.replace("fn main", "#[inline]\nfn main"),
        ),
        ("a comma", CODE.replace("number: u32 ", "number: u32, ")),
        (
            "code made a comment",
            CODE.replace("let name", "// let name"),
        ),
    ];
    for (what, changed) in changes {
        assert_ne!(changed, CODE, "{what} changes the file");
        // Commenting out a line leaves the brackets matched.
        assert!(!same(CODE, &changed), "{what}");
    }
}

#[test]
fn tokens_are_told_apart_when_run_together() {
    for (one, other) in [
        ("a && b", "a & & b"),
        ("ab", "a b"),
        ("1.0", "1 . 0"),
        ("(a) b", "(a b)"),
        ("[a]", "(a)"),
        ("\"a\" \"b\"", "\"ab\""),
        ("a", "'a'"),
        ("a", "\"a\""),
    ] {
        assert!(!same(one, other), "{one} and {other}");
    }
}

#[test]
fn doc_comments_stay_where_a_macro_could_use_them() {
    let kept = [
        ("a macro's call", "make! { /// One.\n struct A; }"),
        (
            "a macro's rules",
            "macro_rules! make { () => { /// One.\n struct A; } }",
        ),
        (
            "an unknown derive",
            "/// One.\n#[derive(Clone, Documented)]\nstruct A;",
        ),
        ("an unknown attribute", "/// One.\n#[documented]\nstruct A;"),
        (
            "an unknown derive on a condition",
            "/// One.\n#[cfg_attr(test, derive(Documented))]\nstruct A;",
        ),
        (
            "one inside a module",
            "mod a { /// One.\n #[tool::documented]\n fn b() {} }",
        ),
    ];
    for (what, code) in kept {
        assert!(!same(code, &code.replace("One", "Two")), "{what}");
    }
    let left_out = [
        "/// One.\n#[derive(Clone, bevy::prelude::Resource)]\nstruct A;",
        "/// One.\n#[cfg_attr(test, derive(Debug), allow(unused))]\nstruct A;",
        "mod a { /// One.\n fn b() {} }",
    ];
    for code in left_out {
        assert!(same(code, &code.replace("One", "Two")), "{code}");
    }
    // Taken from a file, a doc comment isn't only a comment.
    let taken = "#[doc = include_str!(\"One.md\")] struct A;";
    assert!(!same(taken, &taken.replace("One", "Two")));
}

#[test]
fn what_isnt_rust_has_no_tokens() {
    for text in ["fn main() {", "let a = \"b;", "#!/bin/sh\n'"] {
        assert_eq!(of(text), None, "{text}");
    }
}
