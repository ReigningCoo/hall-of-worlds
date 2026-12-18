//! What the pointer names another creature as.

use shared::behaviour::Caste;
use shared::id::Id;
use shared::lang::Lang;
use shared::mob::EntityLook;
use shared::sheet::Trait;

use crate::common::HoverName;

/// What the pointer names another as: a companion by its name and whose it
/// is ("Brindle, Ana's dog", in `lang`; "Brindle, your dog" when it is the
/// player's own, `me`), a player by their character's name, a
/// named mob by its name and occupation ("Mara Tull, cook", in `lang`), any
/// other mob by its kind (a hive member's with its breed's colour and caste,
/// `hive_name`).
pub(super) fn hover_name(look: &EntityLook, me: Option<Id>, lang: &Lang) -> HoverName {
    let titled = (look.title.as_ref()).and_then(|title| title.text(lang).ok());
    let creature = look.kind.def().name;
    let owned = (look.companion.as_ref()).and_then(|companion| {
        let name = look.name.as_deref().unwrap_or(creature);
        let mine = me == Some(companion.owner);
        companion.hover(name, creature, mine, lang).ok()
    });
    HoverName(
        owned
            .or_else(|| look.name.clone())
            .or(titled)
            .or_else(|| hive_name(look))
            .unwrap_or_else(|| look.kind.def().name.to_owned()),
    )
}

/// A hive member by its look: its kind with its colour before the last word
/// unless it is its kind's first (a black ant is a "Giant Ant", a red one a
/// "Giant Red Ant"), then its caste: "Giant Red Ant Soldier".
fn hive_name(look: &EntityLook) -> Option<String> {
    let caste = Caste::of_look(&look.appearance, look.kind)?;
    let name = look.kind.def().name;
    let first = (Trait::CoatColour.choices_for(look.kind).first()).map(|choice| choice.name);
    let coloured = match look.appearance.choice(look.kind, Trait::CoatColour) {
        Some(colour) if Some(colour.name) != first => match name.rsplit_once(' ') {
            Some((front, last)) => format!("{front} {} {last}", colour.name),
            None => format!("{} {name}", colour.name),
        },
        _ => name.to_owned(),
    };
    Some(format!("{coloured} {}", caste.name()))
}

#[cfg(test)]
mod tests;
