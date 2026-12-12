//! Settings' Gameplay page's fight rows: "Show Damage Numbers" (on by
//! default), whether harm and healing float up over whoever took it
//! (`common::CombatPrefs`, `damage_numbers`).

use bevy::prelude::*;

use crate::common::{CombatPrefs, Preferences};
use crate::dom::{Dom, UiEvent, UiValue};

const NUMBERS: &str = "settings.gameplay/damage_numbers";

/// Shows the switch as the preferences hold it.
pub(in crate::system_menu) fn show_combat_rows(
    preferences: Res<Preferences>,
    mut dom: Dom,
    mut shown: Local<Option<CombatPrefs>>,
) {
    let now = preferences.combat;
    if *shown == Some(now) {
        return;
    }
    dom.set_flag(NUMBERS, "checked", now.damage_numbers);
    dom.set(
        "settings.gameplay/damage_numbers_row",
        "title",
        "Floats the harm and healing anyone in sight takes up over them: \
         your own fights' larger, criticals bold.",
    );
    *shown = Some(now);
}

pub(in crate::system_menu) fn use_combat_rows(
    mut events: MessageReader<UiEvent>,
    mut preferences: ResMut<Preferences>,
) {
    for event in events.read() {
        let UiValue::Flag(on) = event.value else {
            continue;
        };
        if event.id.parts() == ("settings.gameplay", "damage_numbers") {
            preferences.combat.damage_numbers = on;
        }
    }
}
