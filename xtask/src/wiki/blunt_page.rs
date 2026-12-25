//! A page per named blunt weapon: its picture, what sets it apart, and a table
//! of its lengths, hands, head, what it is made of, its blows, its skill,
//! whether it is thrown or ensnares, its weight and size in a pack.

use shared::blunt::{Back, Build, Family, Head, Join, Top};
use shared::material::Material;
use shared::smithing::SMITHS_HAMMERS;
use shared::woodwork::MALLET;

use super::blunt_facts::Facts;
use super::blunt_family::{FamilyPage, skill};
use super::blunt_words::{self, either, file_name, parts};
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
    let tool = if facts.tool { work(name) } else { "" };
    format!(
        "---
title: {name}
nav_order: {order}
parent: {family_title}
grand_parent: Blunt weapons
---

<!-- Written by `cargo xtask wiki` from the game's blunt weapons: change them, not this page. -->

# {name}

![{name}]({{{{ '/assets/blunt-weapons/{picture}.png' | relative_url }}}})

{line}{tool} One of the [{family_lower}](./). No two are quite alike: this is what one usually is.

| | |
| - | - |
{table}",
        family_title = family.title,
        family_lower = family.title.to_lowercase(),
    )
}

/// What a work tool is for: some crafts need theirs, the rest only fight yet.
fn work(name: &str) -> &'static str {
    if SMITHS_HAMMERS.contains(&name) {
        " A work tool: [Smithing](../../smithing)'s hot steps and peening in [repairs](../../durability) need one, and it can be fought with."
    } else if name == MALLET {
        " A work tool: joinery in [Woodwork](../../woodwork) needs one, and it can be fought with."
    } else {
        " A work tool, for now only used to fight."
    }
}

/// The table's rows, by what it is made like; an empty one is left out.
fn rows(family: &FamilyPage, facts: &Facts) -> Vec<(&'static str, String)> {
    let mut rows = lengths(facts);
    rows.push(("Hands", either(&facts.hands, blunt_words::hands)));
    // A plain stick's end, or a whip's lash, goes without saying.
    let plain = match facts.build {
        Build::Lash => Head::Lash,
        _ => Head::Plain,
    };
    rows.push(("Head", parts(&facts.heads, plain, blunt_words::head)));
    rows.push(("On top", parts(&facts.tops, Top::None, blunt_words::top)));
    rows.push((
        "Behind the head",
        parts(&facts.backs, Back::None, blunt_words::back),
    ));
    if matches!(facts.build, Build::Joined | Build::Cord) {
        rows.push((
            "Joined by",
            parts(&facts.joins, Join::None, blunt_words::join),
        ));
    }
    rows.extend(materials(facts));
    rows.push(("Blows", blunt_words::shares(facts.shares)));
    rows.push(("Noise", either(&facts.loudness, blunt_words::loudness)));
    let skill = match family.family {
        Family::Fist => "Unarmed: you punch with it".to_owned(),
        other => format!("{}, and the weapon's own under it", skill(other)),
    };
    rows.push(("Skill", skill));
    if let Some(snare) = facts.snare {
        rows.push(("Ensnares", blunt_words::snare(snare).to_owned()));
    }
    if facts.thrown {
        let thrown = match facts.on_a_line {
            true => "Yes, with Ranged Attack, on its cord, and pulled back",
            false => "Yes, with Ranged Attack",
        };
        rows.push(("Thrown", thrown.to_owned()));
    }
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

/// Its lengths, as its build measures them.
fn lengths(facts: &Facts) -> Vec<(&'static str, String)> {
    let (head, handle) = (centimetres(facts.head), centimetres(facts.handle));
    match facts.build {
        Build::Shaft | Build::Thickened | Build::Top => {
            vec![("Length", centimetres(facts.length))]
        }
        Build::Side => vec![("Haft", handle), ("Head, front to back", head)],
        Build::Joined => vec![("Handle", handle), ("Hanging part", head)],
        Build::Cord => vec![("Cord", handle)],
        Build::Lash => vec![("Handle", handle), ("Lash", head)],
        Build::Hand => vec![("Across the knuckles", head)],
    }
}

/// What its parts are made of: one row if it is all one material.
fn materials(facts: &Facts) -> Vec<(&'static str, String)> {
    let heads = either(&facts.head_materials, Material::name);
    let hafts = either(&facts.haft_materials, Material::name);
    let (head, haft) = match facts.build {
        Build::Hand => return vec![("Made of", heads)],
        Build::Shaft => return vec![("Made of", hafts)],
        Build::Cord => ("Weights", "Cord"),
        Build::Lash => ("Lash", "Handle"),
        Build::Joined => ("Head", "Handle"),
        Build::Thickened | Build::Top | Build::Side => ("Head", "Haft"),
    };
    if heads == hafts {
        return vec![("Made of", heads)];
    }
    let head = match head {
        "Head" => "Head of",
        "Weights" => "Weights of",
        _ => "Lash of",
    };
    let haft = match haft {
        "Cord" => "Chain or cord of",
        "Handle" => "Handle of",
        _ => "Haft of",
    };
    vec![(head, heads), (haft, hafts)]
}
