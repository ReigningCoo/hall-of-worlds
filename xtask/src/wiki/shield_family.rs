//! A page per shield family under the Shields page (`docs/shields/index.md`,
//! written by hand): what the family shares, its plain names, and a table of
//! its designs, each with a page of its own.

use shared::shield::{Design, Family, designs, rolled_designs};

use super::blunt_words::file_name;
use super::shield_facts::facts;
use super::shield_lines::LINES;
use super::shield_page;
use super::weapon_page::centimetres;

/// A family's page: its title, folder and what its shields share.
pub(super) struct FamilyPage {
    pub family: Family,
    pub title: &'static str,
    pub folder: &'static str,
    pub intro: &'static str,
}

pub(super) const FAMILIES: [FamilyPage; 4] = [
    FamilyPage {
        family: Family::Buckler,
        title: "Bucklers",
        folder: "bucklers",
        intro: "Small shields held in the fist at arm's length, moving with your weapon hand to turn blows aside, and odd parrying shields.",
    },
    FamilyPage {
        family: Family::Round,
        title: "Round shields",
        folder: "round-shields",
        intro: "Round shields from about half a metre to a metre across, and the ovals, crescents and notched shields about as long as they are wide.",
    },
    FamilyPage {
        family: Family::Kite,
        title: "Kite shields",
        folder: "kite-shields",
        intro: "Shields pointed at the bottom: kites, heaters and their kin, first for riders, then for everyone.",
    },
    FamilyPage {
        family: Family::Tower,
        title: "Tower shields",
        folder: "tower-shields",
        intro: "Body shields: curved, long, long and narrow, or standing, covering most of you.",
    },
];

/// A design's line, which every one must have.
pub(super) fn line_of(name: &str) -> &'static str {
    LINES
        .iter()
        .find(|(named, _)| *named == name)
        .map(|(_, line)| *line)
        .unwrap_or_else(|| panic!("{name} has no line in wiki/shield_lines.rs"))
}

/// The designs of a family that are made (not only names), by file name.
pub(super) fn made(family: Family) -> Vec<Design> {
    let mut made: Vec<Design> = (rolled_designs())
        .map(|(design, ..)| design)
        .filter(|design| design.family() == family)
        .collect();
    made.sort_by_key(|design| file_name(design.name()));
    made
}

/// Every page under `docs/shields`, by its path from there, with its text.
pub(super) fn pages() -> Vec<(String, String)> {
    let mut pages = Vec::new();
    for (at, family) in FAMILIES.iter().enumerate() {
        let mut rows = String::new();
        for (order, design) in made(family.family).into_iter().enumerate() {
            let name = design.name();
            let facts = facts(design);
            let line = line_of(name);
            let file = file_name(name);
            let text = shield_page::page(name, family, &facts, line, order + 1);
            pages.push((format!("{}/{file}.md", family.folder), text));
            rows += &format!(
                "| [{name}]({file}) | {} | {line} |\n",
                centimetres((facts.height.0 * 10, facts.height.1 * 10)),
            );
        }
        pages.push((
            format!("{}/index.md", family.folder),
            family_page(family, at + 1, &rows),
        ));
    }
    pages
}

/// The names a family's shields go by when made at another size by chance.
fn plain_names(family: Family) -> String {
    let mut names: Vec<&str> = Vec::new();
    for design in designs().filter(|design| design.family() == family) {
        let name = design.generic().name();
        if !names.contains(&name) {
            names.push(name);
        }
    }
    names.join(", ")
}

fn family_page(family: &FamilyPage, order: usize, rows: &str) -> String {
    format!(
        "---
title: {title}
nav_order: {order}
parent: Shields
grand_parent: Items
has_children: true
---

<!-- Written by `cargo xtask wiki` from the game's shields: change them, not this page. -->

# {title}

{intro} Trained by the {leaf} part of the Defence skill. Back to [Shields](../).

## Plain names

A shield of this family made larger or smaller than usual by chance goes by a plain name: {plain}.

## Named {lower}

Each has its own page. Heights are top to bottom as held, those it can be made in; a round one's is across.

| Name | Height | What sets it apart |
| ---- | ------ | ------------------ |
{rows}",
        title = family.title,
        intro = family.intro,
        leaf = family.family.name(),
        plain = plain_names(family.family),
        lower = family.title.to_lowercase(),
    )
}
