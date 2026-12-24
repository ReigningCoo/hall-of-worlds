//! A chat line's words: how long they count as, what is taken out of them,
//! and the items written in them swapped for others (the server's snapshots).

use crate::id::Id;
use crate::item_text::{LONGEST_TOKEN, Piece, item_token, pieces};

/// The most a line may be, in characters, each item or kind written in it
/// counting as one.
pub const MAX_CHAT: usize = 256;

/// How long a line counts as: characters, an item or kind as one.
pub fn length(text: &str) -> usize {
    pieces(text)
        .iter()
        .map(|piece| match piece {
            Piece::Text(words) => words.chars().count(),
            Piece::Item(_) | Piece::Kind(_) => 1,
        })
        .sum()
}

/// Whether a line is short enough to send: by its bytes first, as no line of
/// `MAX_CHAT` can take more than that many of the longest items and kinds.
pub fn fits(text: &str) -> bool {
    text.len() <= MAX_CHAT * LONGEST_TOKEN && length(text) <= MAX_CHAT
}

/// The words on one line, trimmed: line breaks (Unicode's own too), tabs and
/// other control characters made spaces, and marks that turn text round left out.
pub fn clean(text: &str) -> String {
    let spaced: String = text
        .chars()
        .filter(|&c| !turns_text(c))
        .map(|c| if breaks_line(c) { ' ' } else { c })
        .collect();
    spaced.trim().into()
}

/// Whether a character starts a new line or paragraph, or is any other
/// control character.
fn breaks_line(c: char) -> bool {
    c.is_control() || matches!(c, '\u{2028}' | '\u{2029}')
}

/// Whether a character changes the direction of the text after it
/// (Unicode's embeddings, overrides and isolates).
pub fn turns_text(c: char) -> bool {
    matches!(c, '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}')
}

/// The text with every item written in it swapped for `swap`'s, everything
/// else kept as it is.
pub fn swap_items(text: &str, mut swap: impl FnMut(Id) -> Id) -> String {
    let mut swapped = String::with_capacity(text.len());
    for piece in pieces(text) {
        match piece {
            Piece::Text(words) => swapped.push_str(words),
            Piece::Item(id) => swapped.push_str(&item_token(swap(id))),
            Piece::Kind(kind) => swapped.push_str(&kind.token()),
        }
    }
    swapped
}
