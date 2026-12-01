//! Secrets (`HOW_..._SECRET`), from a variable or the file `<name>_FILE` names.

use std::{env, fs};

use bevy::log::info;

/// A secret (`HOW_..._SECRET`): the contents of the file `<name>_FILE` names,
/// if that is set, which wins over `<name>` itself (for Docker's secrets and the
/// like). `None` if neither is set; blank counts as not set, and the spaces and
/// line ends round a value are left out. An error if the file can't be read.
pub(crate) fn secret(name: &str) -> Result<Option<String>, String> {
    secret_value(name, |variable| env::var(variable).ok())
}

/// `secret`, with the variables from `get`.
pub(crate) fn secret_value(
    name: &str,
    get: impl Fn(&str) -> Option<String>,
) -> Result<Option<String>, String> {
    let set = |variable: &str| get(variable).filter(|value| !value.trim().is_empty());
    let file = format!("{name}_FILE");
    let Some(path) = set(&file) else {
        return Ok(set(name).map(|value| value.trim().to_owned()));
    };
    if set(name).is_some() {
        info!("{file} and {name} are both set: the file is used");
    }
    let path = path.trim();
    let text =
        fs::read_to_string(path).map_err(|error| format!("{file}: can't read {path} ({error})"))?;
    Ok(Some(text.trim().to_owned()).filter(|text| !text.is_empty()))
}
