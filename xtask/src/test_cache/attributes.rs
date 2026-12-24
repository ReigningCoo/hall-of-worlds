//! Which doc comments can be left out of a source file's tokens. To a macro a
//! doc comment is an attribute, `#[doc = "..."]`, that it could put to use, as
//! Bevy's `Reflect` does with its `reflect_documentation` feature (off here:
//! `token_key` checks). So only macros listed here, looked through for uses of
//! doc comments, are trusted to ignore them.

use proc_macro2::{Delimiter, TokenStream, TokenTree};

/// Derive macros that ignore doc comments.
const DERIVES: &[&str] = &[
    // Rust's own.
    "Clone",
    "Copy",
    "Debug",
    "Default",
    "Eq",
    "Hash",
    "Ord",
    "PartialEq",
    "PartialOrd",
    // serde's.
    "Deserialize",
    "Serialize",
    // Bevy's.
    "AsBindGroup",
    "Asset",
    "Component",
    "Deref",
    "DerefMut",
    "EntityEvent",
    "Event",
    "Message",
    "Reflect",
    "Resource",
    "ShaderType",
    "States",
    "SystemParam",
    "SystemSet",
    "TypePath",
];

/// Attributes that aren't macros (Rust's own, and those the derives above
/// read), and macros that pass what they are on through unchanged.
const ATTRIBUTES: &[&str] = &[
    "allow",
    "cfg",
    "default",
    "deny",
    "doc",
    "expect",
    "ignore",
    "inline",
    "link",
    "macro_export",
    "macro_use",
    "must_use",
    "non_exhaustive",
    "path",
    "repr",
    "should_panic",
    "test",
    "unsafe",
    "warn",
    // The derives' own.
    "bind_group_data",
    "entity_event",
    "reflect",
    "require",
    "sampler",
    "serde",
    "texture",
    "uniform",
    // Bevy's, on `main`.
    "bevy_main",
    // rustfmt's, `rustfmt::skip`.
    "skip",
];

/// Whether every derive and attribute in the file is listed above.
pub(crate) fn all_known(stream: &TokenStream) -> bool {
    let trees: Vec<TokenTree> = stream.clone().into_iter().collect();
    trees.iter().enumerate().all(|(at, tree)| {
        let TokenTree::Group(group) = tree else {
            return true;
        };
        if is_attribute(&trees[..=at]) {
            is_known(group.stream())
        } else {
            all_known(&group.stream())
        }
    })
}

/// How many of the trees at the start of `trees` are a doc comment, if they
/// are one: `#` (`!`) and `[doc = "..."]`.
pub(crate) fn doc_at(trees: &[TokenTree]) -> Option<usize> {
    let length = match trees {
        [TokenTree::Punct(hash), TokenTree::Group(_), ..] if hash.as_char() == '#' => 2,
        [
            TokenTree::Punct(hash),
            TokenTree::Punct(bang),
            TokenTree::Group(_),
            ..,
        ] if hash.as_char() == '#' && bang.as_char() == '!' => 3,
        _ => return None,
    };
    let TokenTree::Group(group) = &trees[length - 1] else {
        return None;
    };
    let inside: Vec<TokenTree> = group.stream().into_iter().collect();
    let is_doc = group.delimiter() == Delimiter::Bracket
        && matches!(
            inside.as_slice(),
            [TokenTree::Ident(name), TokenTree::Punct(equals), TokenTree::Literal(_)]
                if name == "doc" && equals.as_char() == '='
        );
    is_doc.then_some(length)
}

/// Whether the last of these is an attribute's `[...]`.
fn is_attribute(trees: &[TokenTree]) -> bool {
    let sign = |tree: &TokenTree, wanted| matches!(tree, TokenTree::Punct(sign) if sign.as_char() == wanted);
    match trees {
        [.., hash, bang, TokenTree::Group(_)] if sign(bang, '!') => sign(hash, '#'),
        [.., hash, TokenTree::Group(_)] => sign(hash, '#'),
        _ => false,
    }
}

/// Whether what is inside one attribute's brackets is known.
fn is_known(attribute: TokenStream) -> bool {
    let trees: Vec<TokenTree> = attribute.into_iter().collect();
    let Some(name) = last_name(&trees) else {
        return false;
    };
    let given = trees.iter().find_map(|tree| match tree {
        TokenTree::Group(group) => Some(split(group.stream())),
        _ => None,
    });
    match name.as_str() {
        "derive" => given.is_some_and(|derives| {
            derives.iter().all(|derive| {
                last_name(derive).is_some_and(|name| DERIVES.contains(&name.as_str()))
            })
        }),
        // A condition, then the attributes there are if it holds.
        "cfg_attr" => given.is_some_and(|parts| {
            let attributes = parts.into_iter().skip(1);
            attributes
                .into_iter()
                .all(|part| is_known(part.into_iter().collect()))
        }),
        name => ATTRIBUTES.contains(&name),
    }
}

/// The last word of the path at the start: `Resource` in `bevy::Resource`.
fn last_name(trees: &[TokenTree]) -> Option<String> {
    let path = trees.iter().take_while(|tree| match tree {
        TokenTree::Ident(_) => true,
        TokenTree::Punct(sign) => sign.as_char() == ':',
        _ => false,
    });
    path.filter_map(|tree| match tree {
        TokenTree::Ident(word) => Some(word.to_string()),
        _ => None,
    })
    .last()
}

/// The parts between commas, without empty ones.
fn split(stream: TokenStream) -> Vec<Vec<TokenTree>> {
    let trees: Vec<TokenTree> = stream.into_iter().collect();
    trees
        .split(|tree| matches!(tree, TokenTree::Punct(sign) if sign.as_char() == ','))
        .filter(|part| !part.is_empty())
        .map(<[TokenTree]>::to_vec)
        .collect()
}
