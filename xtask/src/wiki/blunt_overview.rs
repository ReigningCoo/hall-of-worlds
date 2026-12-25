//! The Blunt weapons page: the families, and what all blunt weapons share
//! (names, blows, noise, ensnaring, throwing, hidden parts, tools).

use super::blunt_family::FamilyPage;

pub(super) fn overview(families: &[FamilyPage]) -> String {
    let families: String = families
        .iter()
        .map(|family| {
            format!(
                "- [{}]({}/): {}\n",
                family.title, family.folder, family.intro
            )
        })
        .collect();
    format!(
        "---
title: Blunt weapons
nav_order: 11
parent: Items
grand_parent: Gameplay
has_children: true
---

<!-- Written by `cargo xtask wiki` from the game's blunt weapons: change them, not this page. -->

# Blunt weapons

Weapons that strike rather than cut, in nine families, from clubs and maces to whips and knuckledusters. As with [Weapons](../weapons/), no two are quite alike: each is made with its own lengths, head and materials, and what it turns out like decides its name. Weapons with a cutting edge, such as the macuahuitl and the kusarigama, are on [Weapons](../weapons/). How to fight with them is on [Fighting](../fighting). Back to [Items](../items).

{families}
## Names

A weapon is called by the named weapon it matches most closely, such as a Morning Star or a Quarterstaff. One that matches none goes by a plain name for its lengths, such as Mace or Great Club. Each family's page lists both.

A weapon made larger or smaller than usual has its size in its name. One that turned out that way by chance goes only by the plain name (Giant Mace), while one made to order keeps its own (Tiny Morning Star).

## Blows

Most of a blunt weapon's harm is blunt, and most armour stops a blunt blow less well than a cut, mail least of all; only padding stops it better. Spikes, beaks and picks add a stab, and a whip's lash can cut. Each weapon's page shows how its blows are shared, as its popup does.

## Noise

Blows are heard, which matters when you sneak. Wood, bone and leather strike quietly and metal as loudly as most weapons, while a sap or a cord's weight is near silent and a long whip cracks loudly.

## Ensnaring

Chain and cord weapons, the chain whip and staves in three sections wind round whoever you strike with them, every blow; other whips wrap round them now and then, more often the more skill you have. Round the legs it trips them and holds them down for a moment; anywhere else it slows them, as bolas do.

## Thrown clubs

The knobkerrie, rungu, waddy and throwing club are swung, or thrown with Ranged Attack; the aklys and the rope dart are thrown on their cords and pulled back.

## Hidden parts

A few weapons hide a spike, a blade or a chain that only the one holding it can see, and it shows in that weapon's popup. Once you are a quarter of the way to mastering the weapon, a blow at a weak place may use it, and the first time in a fight it catches your foe off guard for a critical hit. After that they know of it.

## Tools

Hammers, mallets, sledgehammers, pickaxes, splitting mauls, crowbars, shovels and threshing flails are made as tools, and each fights like the family it is in. A hammer or sledgehammer is also what [Smithing](../smithing) and some [repairs](../durability) need, and a mallet what [Woodwork](../woodwork) needs. For now the rest are only used to fight.

## Weights and pictures

Weights are for an ordinary-sized weapon in its usual materials; its size and what it is made of change them. Each picture shows one weapon of that name, as the game draws it.
"
    )
}
