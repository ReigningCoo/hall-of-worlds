//! The Blunt weapons page and a page per family: what the family shares, its
//! plain names, and a table of its named weapons, each with a page of its own.

use shared::blunt::{Family, generic_names, named_weapons};

use super::blunt_facts::facts;
use super::blunt_lines::LINES;
use super::blunt_overview::overview;
use super::blunt_page;
use super::blunt_words::file_name;
use super::weapon_page::centimetres;

/// A family's page: its title, folder and what its weapons share.
pub(super) struct FamilyPage {
    pub family: Family,
    pub title: &'static str,
    pub folder: &'static str,
    pub intro: &'static str,
}

const fn page(
    family: Family,
    title: &'static str,
    folder: &'static str,
    intro: &'static str,
) -> FamilyPage {
    FamilyPage {
        family,
        title,
        folder,
        intro,
    }
}

pub(super) const FAMILIES: [FamilyPage; 9] = [
    page(
        Family::Club,
        "Clubs",
        "clubs",
        "One piece of wood, heavier at the striking end, or lead in leather on a short grip. Some are thrown as well as swung.",
    ),
    page(
        Family::Mace,
        "Maces",
        "maces",
        "A heavy head of metal, stone or wood on the end of a haft: round, flanged or spiked.",
    ),
    page(
        Family::Hammer,
        "Hammers and picks",
        "hammers",
        "A head across the haft, as an axe's, with a hammer's face, a pick or both: war hammers, the long hammers and picks on poles, and hammers and picks made as tools.",
    ),
    page(
        Family::Flail,
        "Flails",
        "flails",
        "A head, or another stick, hanging from a handle on a chain, rope, thong or rings, swung round to strike. Staves in three sections wind round what they strike.",
    ),
    page(
        Family::Chain,
        "Chain and cord weapons",
        "chain-weapons",
        "Weights or a dart on a chain or cord with no handle, whirled and swung. They wind round whoever they strike.",
    ),
    page(
        Family::Staff,
        "Staves",
        "staves",
        "Poles and sticks of wood, plain or shod with iron, from walking sticks to staves longer than you are tall.",
    ),
    page(
        Family::Stick,
        "Short sticks",
        "short-sticks",
        "Batons, side-handled sticks, forked and hooked irons, war fans and sticks held in the fist, for one hand.",
    ),
    page(
        Family::Whip,
        "Whips",
        "whips",
        "A lash on a handle, from riding crops to long bullwhips. The longer lashes crack loudly, and a lash can wrap round whoever it strikes.",
    ),
    page(
        Family::Fist,
        "Knuckledusters",
        "knuckledusters",
        "Held in the fist or wound round the hand, to make a punch hit harder: you still punch.",
    ),
];

/// A named weapon's line, which every one must have.
pub(super) fn line_of(name: &str) -> &'static str {
    LINES
        .iter()
        .find(|(named, _)| *named == name)
        .map(|(_, line)| *line)
        .unwrap_or_else(|| panic!("{name} has no line in wiki/blunt_lines.rs"))
}

/// Every blunt weapons page, by its path from `docs/blunt-weapons`, with its text.
pub(super) fn pages() -> Vec<(String, String)> {
    let mut pages = vec![("index.md".to_owned(), overview(&FAMILIES))];
    for (at, family) in FAMILIES.iter().enumerate() {
        let mut named = named_weapons(family.family);
        named.sort_by_key(|name| file_name(name));
        let mut rows = String::new();
        for (order, name) in named.into_iter().enumerate() {
            let facts = facts(name);
            let line = line_of(name);
            let file = file_name(name);
            let text = blunt_page::page(name, family, &facts, line, order + 1);
            pages.push((format!("{}/{file}.md", family.folder), text));
            let tool = if facts.tool { " (a tool)" } else { "" };
            rows += &format!(
                "| [{name}]({file}){tool} | {} | {line} |\n",
                centimetres(facts.length),
            );
        }
        let text = family_page(family, at + 1, &rows);
        pages.push((format!("{}/index.md", family.folder), text));
    }
    pages
}

fn family_page(family: &FamilyPage, order: usize, rows: &str) -> String {
    let plain = generic_names(family.family).join(", ");
    format!(
        "---
title: {title}
nav_order: {order}
parent: Blunt weapons
grand_parent: Items
has_children: true
---

<!-- Written by `cargo xtask wiki` from the game's blunt weapons: change them, not this page. -->

# {title}

{intro} Fought with the {skill} skill. Back to [Blunt weapons](../).

## Plain names

A weapon of this family that matches none of the named ones below, or that was made larger or smaller by chance, goes by a plain name for its lengths: {plain}.

## Named {lower}

Each has its own page. Lengths are end to end, those it can be made in: a hammer's haft, a flail with its head hanging, a chain weapon's cord, a whip with its lash, a knuckleduster across the knuckles.

| Name | Length | What sets it apart |
| ---- | ------ | ------------------ |
{rows}",
        title = family.title,
        intro = family.intro,
        skill = skill(family.family),
        lower = family.title.to_lowercase(),
    )
}

/// The skill a family is fought with.
pub(super) fn skill(family: Family) -> &'static str {
    match family {
        Family::Fist => "Unarmed",
        Family::Club => "Club",
        Family::Mace => "Mace",
        Family::Hammer => "Hammer",
        Family::Flail => "Flail",
        Family::Chain => "Chain",
        Family::Staff => "Staff",
        Family::Stick => "Stick",
        Family::Whip => "Whip",
    }
}
