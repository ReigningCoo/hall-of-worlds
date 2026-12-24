//! A Rust source file as the compiler sees it once its layout is gone: its
//! tokens, without comments, blank lines or where anything is.
//!
//! Doc comments reach macros as attributes, so they are only left out where
//! no macro can use them (`attributes`): not inside a macro's call, nor in a
//! file with a derive or attribute macro that isn't known to ignore them.

use super::attributes;
use proc_macro2::{Delimiter, Spacing, TokenStream, TokenTree};

/// One token, or one end of a pair of brackets.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Token {
    Open(char),
    Close(char),
    Word(String),
    /// A sign, and whether another follows with no gap: `&&` isn't `& &`.
    Sign(char, bool),
    /// A number, text or character, as written.
    Literal(String),
}

/// The file's tokens, or `None` if it can't be read as Rust.
pub(crate) fn of(source: &str) -> Option<Vec<Token>> {
    let stream: TokenStream = source.parse().ok()?;
    let keep_docs = !attributes::all_known(&stream);
    let mut tokens = Vec::new();
    add(stream, keep_docs, &mut tokens);
    Some(tokens)
}

/// The tokens as bytes to hash; no two lists of tokens give the same.
pub(crate) fn bytes(tokens: &[Token]) -> Vec<u8> {
    let mut bytes = Vec::new();
    for token in tokens {
        match token {
            Token::Open(bracket) => bytes.extend([b'o', *bracket as u8]),
            Token::Close(bracket) => bytes.extend([b'c', *bracket as u8]),
            Token::Sign(sign, joined) => bytes.extend([b's', *sign as u8, u8::from(*joined)]),
            Token::Word(text) => add_text(b'w', text, &mut bytes),
            Token::Literal(text) => add_text(b'l', text, &mut bytes),
        }
    }
    bytes
}

fn add_text(kind: u8, text: &str, bytes: &mut Vec<u8>) {
    bytes.push(kind);
    bytes.extend((text.len() as u64).to_le_bytes());
    bytes.extend(text.as_bytes());
}

fn add(stream: TokenStream, keep_docs: bool, tokens: &mut Vec<Token>) {
    let trees: Vec<TokenTree> = stream.into_iter().collect();
    let mut at = 0;
    while at < trees.len() {
        if !keep_docs && let Some(length) = attributes::doc_at(&trees[at..]) {
            at += length;
            continue;
        }
        match &trees[at] {
            TokenTree::Group(group) => {
                let (open, close) = match group.delimiter() {
                    Delimiter::Parenthesis => ('(', ')'),
                    Delimiter::Brace => ('{', '}'),
                    Delimiter::Bracket => ('[', ']'),
                    Delimiter::None => (' ', ' '),
                };
                tokens.push(Token::Open(open));
                let keep_docs = keep_docs || is_macro_call(&trees[..at]);
                add(group.stream(), keep_docs, tokens);
                tokens.push(Token::Close(close));
            }
            TokenTree::Ident(word) => tokens.push(Token::Word(word.to_string())),
            TokenTree::Punct(sign) => {
                let joined = sign.spacing() == Spacing::Joint;
                tokens.push(Token::Sign(sign.as_char(), joined));
            }
            TokenTree::Literal(literal) => tokens.push(Token::Literal(literal.to_string())),
        }
        at += 1;
    }
}

/// Whether brackets after these are what a macro is given: `name! (...)`, or
/// `macro_rules! name {...}`.
fn is_macro_call(before: &[TokenTree]) -> bool {
    let bang = |tree: &TokenTree| matches!(tree, TokenTree::Punct(sign) if sign.as_char() == '!');
    match before {
        [.., TokenTree::Ident(_), last] if bang(last) => true,
        [.., TokenTree::Ident(_), sign, TokenTree::Ident(_)] => bang(sign),
        _ => false,
    }
}

#[cfg(test)]
mod tests;
