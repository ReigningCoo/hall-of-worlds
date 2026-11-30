//! A page per named ranged weapon: its picture, what sets it apart, and a table
//! of its length, draw, hands, materials, shape, weight and size in a pack.

use shared::material::Material;
use shared::ranged::{Design, Family, Profile, Spanning};

use super::ranged_facts::Facts;
use super::ranged_family::FamilyPage;
use super::weapon_page::{about_weight, cells, centimetres, file_name};

pub(super) fn page(
    design: Design,
    family: &FamilyPage,
    facts: &Facts,
    line: &str,
    order: usize,
) -> String {
    let name = design.name();
    let picture = file_name(name);
    let (main, second) = parts(design);
    let mut rows = vec![("Length", centimetres(facts.length))];
    if let Some((low, high)) = facts.draw {
        rows.push(("Draw weight", span_of(low, high, "kgf")));
    }
    let hands = if facts.hands >= 2 {
        "Two hands"
    } else {
        "One hand"
    };
    rows.push(("Hands", hands.to_owned()));
    rows.push((main, either(&facts.mains, Material::name)));
    if !facts.seconds.is_empty() {
        rows.push((second, either(&facts.seconds, Material::name)));
    }
    if family.family == Family::Bow {
        rows.push(("Shape", either(&facts.profiles, profile)));
    }
    if !facts.spannings.is_empty() {
        rows.push(("Spanning", either(&facts.spannings, spanning)));
    }
    rows.push((
        "Weight",
        format!(
            "{} in its usual materials; its size and what it is made of change it",
            about_weight(facts.grams)
        ),
    ));
    rows.push(("Takes up", cells(&facts.shapes)));
    let table: String = rows
        .iter()
        .map(|(what, says)| format!("| {what} | {says} |\n"))
        .collect();
    format!(
        "---
title: {name}
nav_order: {order}
parent: {family_title}
grand_parent: Ranged weapons
---

<!-- Written by `cargo xtask wiki` from the game's ranged weapons: change them, not this page. -->

# {name}

![{name}]({{{{ '/assets/ranged-weapons/{picture}.png' | relative_url }}}})

{line} One of the [{family_lower}](./). No two are quite alike: this is what one usually is.

| | |
| - | - |
{table}",
        family_title = family.title,
        family_lower = family.title.to_lowercase(),
    )
}

/// What its main and second parts are called.
fn parts(design: Design) -> (&'static str, &'static str) {
    match design.family() {
        Family::Bow => ("Limbs", "String"),
        Family::Crossbow => ("Prod", "Stock"),
        Family::Sling if design == Design::StaffSling => ("Staff", "Sling"),
        Family::Sling => ("Cords", "Pouch"),
        Family::Dart => ("Head", "Shaft"),
        Family::Bolas => ("Weights", "Cords"),
        Family::Net => ("Net", "Weights"),
        Family::Blowgun => ("Tube", "Mouthpiece"),
        Family::SpearThrower => ("Board", "Spur"),
        _ => ("Made of", "Fittings"),
    }
}

/// A span of whole numbers with a unit.
fn span_of(low: u16, high: u16, unit: &str) -> String {
    if low >= high {
        format!("About {low} {unit}")
    } else {
        format!("{low} to {high} {unit}")
    }
}

/// The values seen, most often first: "Yew", or "Mostly yew; some elm; some ash".
fn either<T: Copy>(seen: &[T], word: fn(T) -> &'static str) -> String {
    let words: Vec<String> = seen
        .iter()
        .take(4)
        .map(|&value| word(value).to_lowercase())
        .collect();
    let text = match words.as_slice() {
        [] => "none".into(),
        [only] => only.clone(),
        [first, rest @ ..] => format!("mostly {first}; some {}", rest.join("; some ")),
    };
    let mut letters = text.chars();
    letters
        .next()
        .map(|first| first.to_uppercase().chain(letters).collect())
        .unwrap_or_default()
}

fn profile(profile: Profile) -> &'static str {
    match profile {
        Profile::Straight => "straight",
        Profile::Reflex => "reflexed: its tips bent forwards",
        Profile::Recurve => "recurved: its tips curling forwards",
        Profile::Deflex => "deflexed: its grip set back",
    }
}

fn spanning(spanning: Spanning) -> &'static str {
    match spanning {
        Spanning::Hand => "by hand",
        Spanning::BeltHook => "with a belt hook",
        Spanning::GoatsFoot => "with a goat's foot",
        Spanning::Pulley => "with a pulley",
        Spanning::Windlass => "with a windlass",
        Spanning::Cranequin => "with a cranequin",
        Spanning::Lever => "with its own lever",
    }
}
