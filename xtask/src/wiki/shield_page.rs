//! A page per shield design: its picture, what sets it apart, and a table of
//! its sizes, how it is made, what is on it, its skill, weight and size in a
//! pack.

use shared::material::Material;
use shared::shield::{Boss, Construction, Facing, Rim};

use super::blunt_words::{capital, either, file_name, parts};
use super::shield_facts::Facts;
use super::shield_family::FamilyPage;
use super::shield_words;
use super::weapon_page::{about_weight, cells, centimetres};

pub(super) fn page(
    name: &str,
    family: &FamilyPage,
    facts: &Facts,
    line: &str,
    order: usize,
) -> String {
    let picture = file_name(name);
    let table: String = rows(family, facts)
        .iter()
        .filter(|(_, says)| !says.is_empty())
        .map(|(what, says)| format!("| {what} | {says} |\n"))
        .collect();
    format!(
        "---
title: {name}
nav_order: {order}
parent: {family_title}
grand_parent: Shields
---

<!-- Written by `cargo xtask wiki` from the game's shields: change them, not this page. -->

# {name}

![{name}]({{{{ '/assets/shields/{picture}.png' | relative_url }}}})

{line} One of the [{family_lower}](./). No two are quite alike: this is what one usually is.

| | |
| - | - |
{table}",
        family_title = family.title,
        family_lower = family.title.to_lowercase(),
    )
}

/// Centimetres as the tables give them.
fn cm((from, to): (u16, u16)) -> String {
    centimetres((from * 10, to * 10))
}

/// The table's rows; an empty one is left out.
fn rows(family: &FamilyPage, facts: &Facts) -> Vec<(&'static str, String)> {
    let mut rows = vec![("Height", cm(facts.height)), ("Width", cm(facts.width))];
    rows.push(("Face", either(&facts.profiles, shield_words::profile)));
    rows.push(("Made", either(&facts.constructions, Construction::name)));
    rows.push(("Of", either(&facts.mains, Material::name)));
    rows.push((
        "Covered with",
        parts(&facts.facings, Facing::None, shield_words::facing),
    ));
    rows.push(("Rim", parts(&facts.rims, Rim::None, shield_words::rim)));
    rows.push(("Boss", parts(&facts.bosses, Boss::None, shield_words::boss)));
    rows.push(("Held by", either(&facts.grips, shield_words::grip)));
    let extras: Vec<&str> = facts
        .extras
        .iter()
        .map(|&e| shield_words::extra(e))
        .collect();
    rows.push(("Always has", capital(&extras.join(", "))));
    if facts.darts > 0 {
        rows.push((
            "Hollow",
            format!("Holds {} darts behind its face", facts.darts),
        ));
    }
    rows.push(("Looks", either(&facts.patterns, shield_words::pattern)));
    rows.push((
        "Skill",
        format!("Defence, and its {} leaf", family.family.name()),
    ));
    rows.push((
        "Weight",
        format!(
            "{} in its usual materials; its size and what it is made of change it",
            about_weight(facts.grams)
        ),
    ));
    rows.push(("Takes up", cells(&facts.shapes)));
    rows
}
