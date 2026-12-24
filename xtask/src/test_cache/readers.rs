//! Finding code whose result could change with a comment or with where a line
//! is: tests that read the project's own sources as text while they run, and
//! macros that say where they are written. A crate's program with any has no
//! token key, unless it is a test module listed here, whose tests are then run
//! apart from the rest whenever the text they read changes.
//!
//! It goes by what paths and macros are written in the code, so it can stop
//! at something harmless: that only means the tests run.

use super::tokens::Token;

/// A test module that reads its crate's sources, in a file of its own.
#[derive(Debug, PartialEq)]
pub(crate) struct SourceTests {
    /// The crate's folder, and the file, from the workspace root.
    pub(crate) package: &'static str,
    pub(crate) file: &'static str,
    /// What the names of its tests start with, to run only them.
    pub(crate) tests: &'static str,
    /// The folder it reads, every file of it.
    pub(crate) reads: &'static str,
}

pub(crate) const SOURCE_TESTS: &[SourceTests] = &[
    SourceTests {
        package: "crates/client",
        file: "crates/client/src/sfx/hooks_tests.rs",
        tests: "sfx::hooks_tests::",
        reads: "crates/client/src",
    },
    SourceTests {
        package: "crates/server",
        file: "crates/server/src/environment/tests.rs",
        tests: "environment::tests::",
        reads: "crates/server/src",
    },
];

/// Folders whose files a test may read by the crate's own path: each is in
/// `RUN_TIME_DATA`, so a change to it changes every key.
const DATA_FOLDERS: &[&str] = &["assets", "dev_areas"];

/// Folders with sources in them.
const SOURCE_FOLDERS: &[&str] = &["crates", "client", "server", "shared", "web_delta", "src"];

/// Words that mean a file deals with files, where a bare `"src"` is a folder
/// (elsewhere it is an attribute in the interface's markup).
const FILE_WORDS: &[&str] = &["File", "OpenOptions", "Path", "PathBuf", "fs"];

/// Macros that say where they are written, or how their code is laid out.
const PLACE_MACROS: &[&str] = &["bsn", "column", "file", "line", "stringify"];

/// Words for where the program was started, or where a panic was.
const PLACE_WORDS: &[&str] = &["PanicHookInfo", "current_dir", "set_hook", "take_hook"];

/// Why a file's result could depend on more than tokens, if it could.
pub(crate) fn depends_on_text(tokens: &[Token]) -> Option<String> {
    let deals_with_files = tokens
        .iter()
        .any(|token| matches!(token, Token::Word(word) if FILE_WORDS.contains(&word.as_str())));
    (0..tokens.len()).find_map(|at| match &tokens[at] {
        Token::Word(word) => {
            let is_macro = matches!(tokens.get(at + 1), Some(Token::Sign('!', _)))
                && matches!(tokens.get(at + 2), Some(Token::Open(_)));
            let says_where = is_macro && PLACE_MACROS.contains(&word.as_str())
                || PLACE_WORDS.contains(&word.as_str())
                || word == "caller" && is_word(tokens, at.checked_sub(3), "Location");
            says_where.then(|| format!("`{word}`"))
        }
        Token::Literal(literal) => {
            let text = text_of(literal)?;
            let found = if is_cargo_folder(text) {
                !reaches_only_data(tokens, at)
            } else {
                text == "PWD" || !is_attribute(tokens, at) && names_sources(text, deals_with_files)
            };
            found.then(|| literal.clone())
        }
        _ => None,
    })
}

/// Whether a file has anything others could use, such as a function that
/// reads the sources for tests elsewhere.
pub(crate) fn shares_anything(tokens: &[Token]) -> bool {
    (0..tokens.len()).any(|at| is_word(tokens, Some(at), "pub"))
}

/// Whether a path leads to sources: `x.rs`, `../src`, `src/x`, or no more
/// than `..`.
fn names_sources(text: &str, deals_with_files: bool) -> bool {
    let parts: Vec<&str> = text
        .split(['/', '\\'])
        .filter(|part| !part.is_empty())
        .collect();
    let dots = |part: &str| part == "." || part == "..";
    let is_path = text.contains(['/', '\\']);
    let sources = |part: &&str| dots(part) || SOURCE_FOLDERS.contains(part);
    text.ends_with(".rs")
        || is_path && parts.contains(&"src")
        || is_path && !parts.is_empty() && parts.iter().all(sources)
        || deals_with_files && (dots(text) || text == "src" || text == "crates")
}

/// Whether the statement with this variable, a folder's path, goes on to a
/// folder of data, and doesn't then go back up.
fn reaches_only_data(tokens: &[Token], at: usize) -> bool {
    let ends = |token: &Token| {
        matches!(
            token,
            Token::Sign(';', _) | Token::Open('{') | Token::Close('}')
        )
    };
    let start = tokens[..at].iter().rposition(ends).map_or(0, |end| end + 1);
    let end = tokens[at..]
        .iter()
        .position(ends)
        .map_or(tokens.len(), |end| at + end);
    let statement = &tokens[start..end];
    let is_data = |token: &Token| {
        let Token::Literal(literal) = token else {
            return false;
        };
        text_of(literal)
            .is_some_and(|text| text.split('/').any(|part| DATA_FOLDERS.contains(&part)))
    };
    let goes_up = |token: &Token| matches!(token, Token::Word(word) if word == "parent" || word == "ancestors");
    statement.iter().any(is_data) && !statement.iter().any(goes_up)
}

/// Whether this text is a file's place in `#[path = "..."]`, or a comment kept
/// as `#[doc = "..."]`.
fn is_attribute(tokens: &[Token], at: usize) -> bool {
    let name = at.checked_sub(2);
    (is_word(tokens, name, "path") || is_word(tokens, name, "doc"))
        && at >= 4
        && tokens[at - 3] == Token::Open('[')
        && matches!(tokens[at - 4], Token::Sign('#' | '!', _))
}

fn is_word(tokens: &[Token], at: Option<usize>, wanted: &str) -> bool {
    let token = at.and_then(|at| tokens.get(at));
    matches!(token, Some(Token::Word(word)) if word == wanted)
}

/// What is between a text's quotes, as written; `None` for numbers.
fn text_of(literal: &str) -> Option<&str> {
    let start = literal.find('"')? + 1;
    literal.get(start..literal.rfind('"')?)
}

/// Whether this names one of cargo's variables that could be a folder, rather
/// than a crate's own details or what it is built for.
fn is_cargo_folder(name: &str) -> bool {
    name.starts_with("CARGO_") && !name.starts_with("CARGO_PKG_") && !name.starts_with("CARGO_CFG_")
}

#[cfg(test)]
mod tests;
