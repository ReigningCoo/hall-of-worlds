//! Doc tests: code in documentation comments, which `cargo test` would run.

/// Lines (from 1) where such code starts: a fence rustdoc takes for Rust, or
/// text four spaces in after a blank line, which Markdown takes for code too.
pub(super) fn find(text: &str) -> Vec<(usize, String)> {
    let mut found = Vec::new();
    // The fence we are inside, if any, and whether a paragraph could start.
    let mut fence: Option<&str> = None;
    let mut after_blank = true;
    for (index, line) in text.lines().enumerate() {
        let Some(comment) = doc_comment(line) else {
            fence = None;
            after_blank = true;
            continue;
        };
        let words = comment.trim();
        let mark = ["```", "~~~"].into_iter().find(|m| words.starts_with(m));
        match (fence, mark) {
            (Some(open), Some(mark)) if open == mark => fence = None,
            (Some(_), _) => {}
            (None, Some(mark)) => {
                fence = Some(mark);
                if is_rust(words.trim_start_matches(['`', '~'])) {
                    found.push((index + 1, "a doc test that never runs".to_owned()));
                }
            }
            (None, None) => {
                if after_blank && comment.starts_with("     ") && !words.is_empty() {
                    let what = "indented text, which is a doc test that never runs";
                    found.push((index + 1, what.to_owned()));
                }
            }
        }
        after_blank = words.is_empty();
    }
    found
}

/// What follows `///` or `//!`, the only doc comments used here.
fn doc_comment(line: &str) -> Option<&str> {
    let line = line.trim_start();
    line.strip_prefix("//!").or_else(|| {
        line.strip_prefix("///")
            .filter(|rest| !rest.starts_with('/'))
    })
}

/// Whether rustdoc runs a fence marked so: it does unless a word names another
/// language, or says to ignore it.
fn is_rust(marks: &str) -> bool {
    marks
        .split([',', ' '])
        .map(str::trim)
        .filter(|mark| !mark.is_empty())
        .all(|mark| {
            matches!(mark, "rust" | "should_panic" | "no_run" | "compile_fail")
                || mark.starts_with("edition")
                || mark.starts_with("standalone")
        })
}
