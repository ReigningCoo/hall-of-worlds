//! The Ranged weapons page and a page per family: what the family shares, its
//! plain names, and a table of its named weapons, each with a page of its own.

use shared::ranged::{Ammo, Design, Family, Head, designs};

use super::ranged_facts::facts;
use super::ranged_lines::LINES;
use super::ranged_page;
use super::weapon_page::{centimetres, file_name};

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

pub(super) const FAMILIES: [FamilyPage; 11] = [
    page(
        Family::Bow,
        "Bows",
        "bows",
        "A stave bent by a string, shooting arrows. Self bows are one piece of wood; laminated bows layers of it; composite bows horn, wood and sinew, far shorter for the same strength; steel bows are rare.",
    ),
    page(
        Family::Crossbow,
        "Crossbows",
        "crossbows",
        "A short bow, the prod, across a stock, shooting bolts. The stronger the prod, the more it takes to span: by hand, or much quicker with a spanning tool on your belt.",
    ),
    page(
        Family::Sling,
        "Slings",
        "slings",
        "A pouch on two cords, whirled and let go, throwing stones, clay shot or lead bullets.",
    ),
    page(
        Family::Dart,
        "Darts and stars",
        "darts",
        "Small weapons thrown by hand: darts with flights, throwing stars, rings and irons.",
    ),
    page(
        Family::Club,
        "Throwing sticks",
        "throwing-sticks",
        "Flat or curved sticks of hard wood or iron, thrown at game or foes. Throwing clubs such as the knobkerrie are clubs, swung or thrown.",
    ),
    page(
        Family::Boomerang,
        "Boomerangs",
        "boomerangs",
        "A bent, flat stick shaped to fly in a curve.",
    ),
    page(
        Family::Bolas,
        "Bolas",
        "bolas",
        "Weights on cords, thrown to wrap round legs and bring down what runs.",
    ),
    page(
        Family::Net,
        "Throwing nets",
        "throwing-nets",
        "A weighted net, thrown to catch and hold.",
    ),
    page(
        Family::Lasso,
        "Lassos",
        "lassos",
        "A rope with a running noose, thrown to catch and pulled to hold.",
    ),
    page(
        Family::Blowgun,
        "Blowguns",
        "blowguns",
        "A long tube that shoots light darts and clay pellets with a breath, held in both hands.",
    ),
    page(
        Family::SpearThrower,
        "Spear-throwers",
        "spear-throwers",
        "A stick or board with a spur at its end that lengthens the arm, throwing long darts much harder than a hand alone.",
    ),
];

/// A design's line, which every one must have.
pub(super) fn line_of(design: Design) -> &'static str {
    let name = design.name();
    LINES
        .iter()
        .find(|(named, _)| *named == name)
        .map(|(_, line)| *line)
        .unwrap_or_else(|| panic!("{name} has no line in wiki/ranged_lines.rs"))
}

/// Every ranged weapons page, by its path from `docs/ranged-weapons`, with its text.
pub(super) fn pages() -> Vec<(String, String)> {
    let mut pages = vec![("index.md".to_owned(), overview())];
    for (at, family) in FAMILIES.iter().enumerate() {
        let mut named: Vec<Design> = designs()
            .filter(|design| design.family() == family.family && !design.is_generic())
            .collect();
        named.sort_by_key(|design| design.name());
        let mut rows = String::new();
        for (order, &design) in named.iter().enumerate() {
            let facts = facts(design);
            let line = line_of(design);
            let file = file_name(design.name());
            let text = ranged_page::page(design, family, &facts, line, order + 1);
            pages.push((format!("{}/{file}.md", family.folder), text));
            rows += &format!(
                "| [{}]({file}) | {} | {line} |\n",
                design.name(),
                centimetres(facts.length),
            );
        }
        let text = family_page(family, at + 1, &rows);
        pages.push((format!("{}/index.md", family.folder), text));
    }
    pages
}

fn overview() -> String {
    let families: String = FAMILIES
        .iter()
        .map(|family| {
            format!(
                "- [{}]({}/): {}\n",
                family.title, family.folder, family.intro
            )
        })
        .collect();
    let ammunition: String = Ammo::ALL
        .iter()
        .map(|&ammo| {
            let shot_by: Vec<&str> = FAMILIES
                .iter()
                .filter(|family| family.family.ammo().contains(&ammo))
                .map(|family| family.title)
                .collect();
            let shot_by = match ammo {
                Ammo::SlingStone | Ammo::ClayShot | Ammo::LeadBullet | Ammo::ClayPellet => {
                    format!("{}, the Bullet Crossbow", shot_by.join(", "))
                }
                _ => shot_by.join(", "),
            };
            format!(
                "| {} | {shot_by} | {} | {} |\n",
                ammo.name(),
                super::weapon_page::about_weight(ammo.grams()),
                ammo.bundle(),
            )
        })
        .collect();
    let heads_of = |ammo| {
        let heads: Vec<String> = Head::of(ammo)
            .iter()
            .map(|(head, _)| head.name().to_lowercase())
            .collect();
        heads.join(", ")
    };
    let (heads, bolt_heads) = (heads_of(Ammo::Arrow), heads_of(Ammo::Bolt));
    format!(
        "---
title: Ranged weapons
nav_order: 12
parent: Items
grand_parent: Gameplay
has_children: true
---

<!-- Written by `cargo xtask wiki` from the game's ranged weapons: change them, not this page. -->

# Ranged weapons

Weapons that shoot or are thrown, by muscle alone, in eleven families. As with [Weapons](../weapons/), no two are quite alike: each is made with its own length, materials and, for bows and crossbows, draw weight, which is how hard it is to pull and how much Strength it asks. Javelins, throwing knives and throwing axes are on [Weapons](../weapons/), as they are blades, and throwing clubs, the aklys and the rope dart on [Blunt weapons](../blunt-weapons/). Back to [Items](../items).

{families}
## Names

A weapon is called by its named kind, such as a Yumi or an Arbalest. One made larger or smaller than usual has its size in its name: by chance only the plain name (Giant Longbow), made to order its own (Tiny Yumi).

## Ammunition

Ammunition stacks by its make, and shops sell it in the numbers below: arrows and bolts by the sheaf. Arrows and bolts are named by their heads ({heads}); bolts only {bolt_heads}. A broken arrow, bolt or dart, or a deformed lead bullet, can still be shot, but much worse.

| Ammunition | Shot by | Weight each | Sold together |
| ---------- | ------- | ----------- | ------------- |
{ammunition}
## Holders and spanning tools

Tied to your belt, a Quiver holds arrows, a Bolt Case bolts, and a Shot Pouch shot, blowgun darts and clay pellets. Reloading from one is quick; from your pack it takes four times as long. Spear-thrower darts have no holder.

A Belt Hook, Goat's Foot, Windlass or Cranequin tied to your belt spans a crossbow much more quickly than your hands: the quickest you have is used, and none is ever needed.

## Weights and pictures

Weights are for an ordinary-sized weapon in its usual materials; its size and what it is made of change them. Each picture shows one weapon of that name, as the game draws it.
"
    )
}

fn family_page(family: &FamilyPage, order: usize, rows: &str) -> String {
    let plain: Vec<&str> = designs()
        .filter(|design| design.family() == family.family && design.is_generic())
        .map(Design::name)
        .collect();
    let plain = plain.join(", ");
    let plain_rule = if rows.is_empty() {
        format!("Every weapon of this family goes by a plain name: {plain}.")
    } else {
        format!(
            "A weapon of this family that is none of the named ones below, or that was made larger or smaller by chance, goes by a plain name: {plain}."
        )
    };
    let named = if rows.is_empty() {
        String::new()
    } else {
        format!(
            "
## Named {lower}

Each has its own page. Lengths are those it can be made in.

| Name | Length | What sets it apart |
| ---- | ------ | ------------------ |
{rows}",
            lower = family.title.to_lowercase()
        )
    };
    format!(
        "---
title: {title}
nav_order: {order}
parent: Ranged weapons
grand_parent: Items
has_children: true
---

<!-- Written by `cargo xtask wiki` from the game's ranged weapons: change them, not this page. -->

# {title}

{intro} Back to [Ranged weapons](../).

## Plain names

{plain_rule}
{named}",
        title = family.title,
        intro = family.intro,
        plain_rule = plain_rule,
    )
}
