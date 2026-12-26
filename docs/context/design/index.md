# Design overview

Hall of Worlds is a multiplayer roguelike in an endless, generated world, seen in 3D from above. This page says what the game is in a paragraph for each topic. Each topic's own file has the full rules, the numbers and the reasons. Read this page first, then only the files a task needs.

**How to read them.** They say what is true now, not how it came to be. "(owner)" marks a decision of the owner's: don't change it without asking. "First guess" marks a number nobody has tuned yet. Each file ends with what is decided but not built, and links to the module context files, which have the files, types and gotchas.

**Keeping them true.** A major decision changes the design file in the same PR. Anything smaller goes in [the decision log](../decisions.md), which is folded into these files as part of making a release.

## The rules under everything

**[Foundations](foundations.md).** The server decides everything. Clients send what they want to do, never results, and only predict. Rules both sides use live in shared code, in whole numbers, and the world is worked out from seeds hashed by position, so it is the same everywhere and only changes are saved. A character is sent only what they could know.

**[Server](server.md).** One program runs single player, an opened game and a public server. It serves the browser client and the game on one port, runs every world its players are in, and saves to files. People play as guests or log in through a provider. An account's email address is never stored, logged or shown to anyone else.

## The world

**[Worlds](worlds.md).** Every planet comes from a seed: its land, climate, suns, moons, tides, weather, rivers and roads. The Hall of Worlds is a marble walkway of 2^33 tiles, with gates onto 2^29 planets, each planet having eight.

**[Places](places.md).** The world map has towns, farms, castles, towers, caves, huts, oases and bandit camps, joined by a wilderness that can be walked. This covers how they are generated, hidden ways in, doors and keys, furniture, traps and trap puzzles.

**[The Way Inn](way-inn.md).** The inn off the Hall where characters start. It has a fixed layout, no fighting, a bar, staff and patrons, a private room for each character, and Garrick Tailor's tutorial.

**[Movement and senses](movement-senses.md).** Creatures are circles that stand anywhere, not on cells. Everything they do takes time, paid for in energy. They see a cone ahead of them, hear noises through walls, smell trails and can be sneaked past. Players and mobs go by the same rules.

## Who is in it

**[Characters](characters.md).** Nine attributes in three rows (Body, Mind, Spirit), chosen with triangles. There are no levels: skills form a tree and grow by use. Ten peoples can be played, on four difficulties from Easy to Ironman. A hidden alignment records deeds.

**[Mobs](mobs.md).** Mobs are creatures like players. They have standing towards others, tempers, bands, drives set as data for each race, and brains trained in an arena to be good to fight rather than hard to beat. They hunt, take things, call for help and lose their nerve. Animals, butchery and giant ants are here too.

**[Social](social.md).** Chat, groups of up to six, and companions: pets, hirelings and escorts. Companions are knocked out rather than killed, take orders, fight by scripts, and can work at crafts.

## Fighting and magic

**[Combat](combat.md).** There is no roll to hit. Every blow in reach does something, and harm depends on the weapon, the skill of both sides, the place struck and the armour there. Shots are real things in flight that can miss. Shields, blunt weapons, poison, bleeding and criticals follow from the same rules.

**[Magic](magic.md).** Players design their own spells from steps: ways of sending magic, then effects. What a step hits is where the next one starts. Mana multiplies with each step and is the real limit.

## Things and making them

**[Items](items.md).** Things have weight and shape, and are carried in grids and bags within bags. Also here: quality and bonuses, sets, hidden curses and blessings, layers of clothing, value, shops and trading, and wear, decay and repair.

**[Food and gathering](food-gathering.md).** Herbs, fruit, vegetables and fungi grow by the world's clock and are known a little at a time. Trees can be felled. Cooking names its dishes by rules and not from a list, and drinks ferment, age and turn.

**[Crafting](crafting.md).** Eight crafts share one shape: a row of steps, each a tool with its own sub-skill, showing what will come out before starting. Crafts depend on each other's parts.

**[Quests](quests.md).** Towns generate quests from their seeds, told as stories in the player's language. Standing with a town opens more of them. The story of the endgame is outlined here and planned in [its own file](../endgame.md).

## What players see and hear

**[Interface](interface.md).** Screens are written in the game's own markup, drawn as parchment. Everything the mouse does works by touch. This covers panels, settings, keys, maps, the camera, the menu of choices and debug tools.

**[Looks and sound](looks-sound.md).** Clear shapes with black outlines and a real light that bounces, all made in code so that it runs in a browser too. This covers models, animation, shadows, item pictures, medieval music and sound effects.

Builds, tests, releases and platforms are in [project](../project.md). The look of each interface piece is in [ui-design](../ui-design.md).

## Decided, not built

Each file has the details. Those marked * are waiting on an answer from the owner.

| Topic | Still to build |
| --- | --- |
| [Foundations](foundations.md) | Sites resetting, players changing cells (digging, breaking walls), a client cache, a stricter server |
| [Server](server.md) | Postgres saves, fewer disk writes, following redirects, a list of public games, posts to Discord |
| [Worlds](worlds.md) | More ways to learn runes, rune gates, tides in the wilderness, lakes, marshes*, each world's own hue |
| [Places](places.md) | Castle wall walks, digging and mining, lock picking, magical traps, rune locks and rune stones, clues to trap puzzles, milling as trade |
| [The Way Inn](way-inn.md) | The circle of runes on the lower floor, Garrick's new words, a successor to Garrick, varied floors, reading the welcome again*, the spare rooms* |
| [Movement and senses](movement-senses.md) | Mobs seeing by the same light as players, tracking by players, scent washed away by rain, riding |
| [Characters](characters.md) | Practising runes, specialising in skills, attributes growing through use, dodging, disguises, starting classes*, alignment's effects, real bonuses for each kind |
| [Mobs](mobs.md) | Players caught off guard, gifts and opinion that matter*, smart bosses, bees, produce from animals, town guards, undead and constructs |
| [Social](social.md) | More chat channels and muting*, riding and pack animals, dogs and cats, hiring people met in the world, players fighting each other* |
| [Combat](combat.md) | Injuries, blows interrupting, shield walls, siege engines, throwing anything, tools used as tools |
| [Magic](magic.md) | Rune magic, cursing items, darkness on a place, Calm and Fear on players, more mixtures*, mobs designing spells |
| [Items](items.md) | Raising quality, commissions, gems in armour, tips and haggling on screen, a coin pouch, bags scaled by size*, bandoliers |
| [Food and gathering](food-gathering.md) | Bakers and farm shops, drying and planting herbs, taking cultures, writing recipe scrolls, magical fuel, moving big casks* |
| [Crafting](crafting.md) | Learning the crafts, masonry, charcoal, gathering dyes and fibre, mining, magical potions, knitting |
| [Quests](quests.md) | The endgame, more rewards, time limits, other ways to finish a step, moral choices, more dungeon entrances |
| [Interface](interface.md) | Gamepad, a mobile action bar, players' own layout, other languages, an interface for mods |
| [Looks and sound](looks-sound.md) | Darker caves, finger bones, more sounds and tunes, pitched roofs, missing creatures such as dragons |
