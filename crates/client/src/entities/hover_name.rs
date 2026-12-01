//! What the pointer names another creature as.

use shared::lang::Lang;
use shared::mob::EntityLook;

use crate::common::HoverName;

/// What the pointer names another as: a player by their character's name, a
/// named mob by its name and occupation ("Mara Tull, cook", in `lang`), any
/// other mob by its kind.
pub(super) fn hover_name(look: &EntityLook, lang: &Lang) -> HoverName {
    let titled = (look.title.as_ref()).and_then(|title| title.text(lang).ok());
    HoverName(
        look.name
            .clone()
            .or(titled)
            .unwrap_or_else(|| look.kind.def().name.to_owned()),
    )
}

#[cfg(test)]
mod tests;
