//! Secrets from environment variables, as the workflows pass them: all of a
//! set or none (a fork, or a run without them), never only some.

use std::env;

use base64::Engine;

/// The value of each named variable, in order; `None` if none is set; an
/// error naming the missing ones if only some are, as that is a mistake in
/// setting them up.
pub(crate) fn all_or_none(names: &[&str]) -> Result<Option<Vec<String>>, String> {
    let values: Vec<Option<String>> = names
        .iter()
        .map(|name| env::var(name).ok().filter(|value| !value.is_empty()))
        .collect();
    if values.iter().all(Option::is_none) {
        return Ok(None);
    }
    let missing: Vec<&str> = names
        .iter()
        .zip(&values)
        .filter(|(_, value)| value.is_none())
        .map(|(name, _)| *name)
        .collect();
    if !missing.is_empty() {
        return Err(format!("secrets missing: {missing:?}"));
    }
    Ok(Some(values.into_iter().flatten().collect()))
}

/// A secret holding a file as base64 (as `base64` writes it, which may wrap
/// lines), decoded; the error names the secret, never its value.
pub(crate) fn decode(name: &str, text: &str) -> Result<Vec<u8>, String> {
    let plain: String = text.split_whitespace().collect();
    base64::engine::general_purpose::STANDARD
        .decode(plain)
        .map_err(|error| format!("{name} isn't base64: {error}"))
}
