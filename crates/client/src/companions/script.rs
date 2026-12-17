//! A hireling's script and toggles in the Companions panel (companions plan
//! PR 12): the script dropdown (its own, the one its kit suits, then every
//! script, greyed with what it lacks), and the Potions, Spells, Coins and
//! Hold checkboxes, each sent to the server as the whole set of toggles.

use shared::companion::{CompanionAsk, Job, Owned, Script, Toggles};

/// The toggles' checkboxes in a row, by id, with their labels.
pub(super) const TOGGLES: [(&str, &str); 4] = [
    ("potions", "Potions"),
    ("spells", "Spells"),
    ("coins", "Coins"),
    ("hold", "Hold"),
];

/// "own", or a script's place in `Script::ALL`, as the dropdown's value.
pub(super) fn script_value(script: Option<Script>) -> String {
    let at = script.and_then(|script| Script::ALL.iter().position(|&one| one == script));
    at.map_or_else(|| "own".to_owned(), |at| at.to_string())
}

/// The script a dropdown's value names: `Some(None)` for its own.
pub(super) fn script_of(value: &str) -> Option<Option<Script>> {
    if value == "own" {
        return Some(None);
    }
    let at = value.parse::<usize>().ok()?;
    Script::ALL.get(at).map(|&script| Some(script))
}

/// What a hireling's script dropdown offers: its own ("Its own (Archer)",
/// its job's or else the one its kit suits),
/// then every script, with what it lacks for one it can't fight by; and
/// which are greyed.
pub(super) fn script_options(one: &Owned) -> (Vec<(String, String)>, Vec<bool>) {
    let kit = one.kit.unwrap_or_default();
    // A hireling's own is its job's, where it has what that needs.
    let own = kit.script_now(one.companion.job.map(Job::script));
    let own = (script_value(None), format!("Its own ({})", own.name()));
    let mut options = vec![own];
    let mut greyed = vec![false];
    for script in Script::ALL {
        let lacks = kit.lacks(script);
        let words = match lacks {
            Some(lack) => format!("{} ({})", script.name(), lack.words()),
            None => script.name().to_owned(),
        };
        options.push((script_value(Some(script)), words));
        greyed.push(lacks.is_some());
    }
    (options, greyed)
}

/// Whether toggle `name` is on in `toggles`.
pub(super) fn toggle_on(toggles: Toggles, name: &str) -> Option<bool> {
    match name {
        "potions" => Some(toggles.potions),
        "spells" => Some(toggles.spells),
        "coins" => Some(toggles.coins),
        "hold" => Some(toggles.hold),
        _ => None,
    }
}

/// The ask a toggle's checkbox makes: every toggle as it is, `name` set to
/// `on`; nothing if it already is.
pub(super) fn toggle_ask(one: &Owned, name: &str, on: bool) -> Option<CompanionAsk> {
    let mut toggles = one.companion.toggles;
    let flag = match name {
        "potions" => &mut toggles.potions,
        "spells" => &mut toggles.spells,
        "coins" => &mut toggles.coins,
        "hold" => &mut toggles.hold,
        _ => return None,
    };
    if *flag == on {
        return None;
    }
    *flag = on;
    Some(CompanionAsk::Toggles {
        who: one.companion.id,
        toggles,
    })
}
