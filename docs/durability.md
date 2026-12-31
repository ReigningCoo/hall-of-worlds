---
title: Condition and repair
nav_order: 18
parent: Items
grand_parent: Gameplay
---

# Condition and repair

Things wear out with use, and food and other living things go off with time. Every item has a **condition**, a percentage of how good it is compared with new. Worn things can be repaired; things that have gone off can't. Back to [Items](items).

## Condition

An item's popup shows its condition ("Condition 87%"), and items that have worn a little have a thin bar under them in your grids. A broken item looks cracked, and so does any ability on the bar that needs it. A notice names a worn or held item when it breaks.

Condition has a **ceiling**: the most repair can bring it back to. A new item's ceiling is 100%. When the ceiling is lower, the popup says so: "Condition 40% (repairs to 90%)".

There are two ways an item loses condition:

- **Wear** comes from use: blows, walking, working with a tool, being worn or carried. It lowers only the condition, so repair brings it back up to the ceiling.
- **Decay** comes with time, to food, hides and the like. It lowers the condition and the ceiling together, and nothing undoes it.

## How well things work

A worn item doesn't lose its use as fast as its condition. Its **effectiveness** falls slowly at first and faster near the end: an item at half its condition still works about three quarters as well, and one at a quarter less than half as well. You needn't keep everything topped up.

The colours in the popup, the grid's bar and the Repair tab follow effectiveness, from green when it works as new to red when it barely works.

At 0% an item is **broken**. It does nothing until repaired, but it can always be repaired.

What wear does depends on the item:

| Item | Worn by | When worn |
| ---- | ------- | --------- |
| Weapons | Each blow that lands, more against harder armour; parrying | Hit less hard |
| Armour | Blows it takes harm off, faster from flanged maces, hammer faces split into points, and beaks and picks | Takes less harm off |
| Shields | Blows and missiles they keep off, by what they are made of: cuts split planks, stabs pierce, blunt blows dent | Block less, and stop fewer missiles |
| Crafting tools | Each step of work, and each blow when felling or splitting | Count as a quality step worse as they wear; a broken tool can't be used |
| Footwear | Walking: hardly on grass, more on roads, most on rough cave and dungeon floors; wet leather wears faster | Their bonuses fall |
| Clothes | Being worn | Their bonuses fall |
| Bags | Being worn or carried | Slower to put things into and take things out of |

Hard things wear soft ones: a steel sword wears leather armour far more than leather wears the sword, and two very hard things wear each other less than two soft ones. Better quality lasts longer. A fine steel weapon still wears on creatures without armour, only slowly.

**Bags:** moving an item into or out of a bag takes a moment, longer the more worn the bag is. For the bags you wear, the time follows how worn they are together. A long move shows a "Rummaging in a bag" bar.

**Loot:** weapons, armour and other gear dropped by creatures you defeat are already a little worn, at 90 to 100%.

Your own body never wears: claws, teeth and hide work the same however much you fight.

## Decay

Food, herbs, fungi, meat, hides and other animal parts, ointments, pastes and potions go off with time. The popup shows how fresh one is and roughly how long it has left: "Fresh 80%, spoils in about 5 hours".

- **Its clock** runs while you carry it, by your time playing, and while it lies on the ground, by real time. Food, herbs and animal parts go off faster where it is warm; ointments, pastes and potions don't mind.
- **Food that is less fresh** does less when eaten: less healing, a shorter [Well Fed](cooking#eating) and shorter effects. Poisons keep all their strength.
- **Materials that are less fresh** make poorer work: a quality step worse as they go stale, in every craft.
- **At 0%** a stack that is counted, such as herbs or fruit, spoils whole. Pieces of meat, hides and organs each have their own clock, so they come off a stack one at a time as they rot. Food turns into **Rotten Food**; hides and other animal parts, herbs, ointments and pastes into **Waste**; and potions into a **Spoiled Potion**.

**Herb pouches:** herbs kept in a [Herb Pouch](controls) go off more slowly: at half the pace in a Poor one, halved again for each quality better, so a Common one keeps them four times as long and a Legendary one sixty-four times. The popup counts it in. Other pouches, bags and holders at your belt keep nothing fresher than your pack does.

**Salting:** drop Salt onto raw meat or a raw hide in your inventory to salt it. Salted meat lasts much longer, and a salted hide stops rotting until it is [tanned](leatherwork#tanning). Dried noodles, finished cheese and other preserved food last longer too.

**Maturing:** nothing goes off while it is still getting better. Drink ageing in a sealed cask, green wood seasoning, dough proving and yeast developing don't decay; decay starts once that has finished. Their own lines in the popup are kept apart from freshness.

Flour, yeast, casks and vessels don't decay. Opened drinks still turn to vinegar in their own time (see [Drinks](drinks)).

## Repair

Use the **Repair** ability to mend worn things. You learn it as soon as you carry something worn and the tools to mend it. Put it on your action bar from the Abilities page (B).

Each kind of item is mended its own way, with its own tools, and some ways use up a little material:

| Way | For | Tools | Uses | Skill |
| --- | --- | ----- | ---- | ----- |
| Sharpening | Metal blades | A **Whetstone**, or a Forge's Grindstone | | Smithing's Precision |
| Peening | Plate and other metal armour, blunt heads | A smith's hammer, with a Forge's Anvil or a Small Anvil | | Smithing's Power |
| Mending mail | Mail and other ring armour | Mail Pliers | Rings | Smithing's Precision |
| Stitching | Leather, cloth, footwear, bags | An Awl | Thread | [Leatherwork](leatherwork)'s Stitching |
| Carving | Wood, bone and the like: shafts, staves, wooden shields | A Chisel or Drawknife | A plank | Woodwork's Carving |

Blacksmiths sell the Whetstone. How much comes back depends on your skill: half of what is missing with none, all of it when you are skilled. Repair never goes past the ceiling. The more it brings back, the longer it takes, with a progress bar while you work. Repairing wears the tools a little.

**Cleaning:** crafting tools (saws, awls, kitchen tools, Alchemy's apparatus, a Forge's anvil and the rest) aren't repaired but cleaned. Cleaning needs no skill, tools or materials, only a few seconds ("Scouring the cauldron…", "Oiling the saw…"), and brings a tool back to its ceiling.

### The Repair tab

Using Repair opens your Character panel on its **Repair** tab, which is there once you have learned Repair. Choosing Repair or Clean on an item opens it with that item chosen. It lists everything that can be repaired or cleaned now, each on a background coloured by how well it works, with its condition and ceiling. It has tabs of its own:

- **Everything:** all of the below.
- **Wearing:** what you wear, hold or have at your belt.
- **Carrying:** everything else you carry, in bags too.
- **Nearby:** the tools on the bench you face, and items lying within reach, which are repaired where they lie.

Click or tap an item's name to choose it. You then see the tools it needs (outlined red when you have none to hand), what it uses, how long it takes and how much will come back. **Repair** or **Clean** starts it.

**At a Forge** its Grindstone and Anvil count as yours. **In a town** you can use its Forge without seeing it, as for [Smithing](smithing): it lends you a Grindstone and an Anvil, which never wear.
