# Decisions since the design files were last brought up to date

How the game works, and why, is in the [design files](design/index.md). This is a short log of smaller decisions not in them yet, newest last.

- **A major decision** (a new system, or a rule that changes how one works) edits the design file in the same PR instead, and isn't logged here.
- **Anything smaller worth keeping** gets an entry here in the same PR, including what the owner decides in conversation: a dated heading, what was decided, and why. Mark the owner's with "(owner)".
- **What only matters to one module** goes in that module's context file, not here.
- **Folding in** is a step of making a release ("Before a release" in `CLAUDE.md`): each entry is worked into its design file, then removed from here. Git keeps the old text.
- Don't reverse a decision without the owner agreeing.

## 2026-12-24: What dying ends, and what waits while logged out

Dying ends what was killing the character or was laid on them to harm them (`Effect::ends_at_death`), and a cast under way; what helps them runs on. A deadly fungus's poison waits while its eater is logged out (owner), started or not, so nobody dies while away; other effects run on by real time, and other poisons never take the last point.

## 2026-12-24: Comments don't run the tests again (owner)

`cargo xtask test` skips a program whose sources only changed in comments or layout, by a second key made from their tokens. It may only ever run too much: whatever isn't accounted for means no such key, and `--all` and `CI` still run everything. How it works is under "Checks" in [project.md](project.md).

## 2026-12-24: What a plan leaves open

A craft never rolls an open choice (any make, any design) as something needing more, or other, material than was put in, while the plan allows anything that can be made. Refusing one piece in three for a choice nobody made read as a fault.

## 2026-12-24: A bottle is a thing of its own (owner)

A bottle has a quality apart from what is in it, with its own price, and keeps it when it is drunk or emptied. Before, a fine potion made its glass as dear as itself. Bottles of different quality no longer stack, as a stack has one price; so that this seldom splits stacks, only empty bottles that are blown, bought or rolled get a quality, and what is sold or found full is in a Common one. Older saves' bottles are Common.

## 2026-12-24: Players near each other share the wilderness's creatures

Players 4 blocks (256 cells) apart or nearer are in one live area, which grows to hold them all, where each used to have their own unless they stood in the middle of another's. Two areas can't both hold a block, so with one each, some of the land round a player had no creatures in it for them. An area's players may be at most 6 blocks across, as its level is made whole; a crowd spread wider has several, and still sees each other.

## 2026-12-24: The wilderness's creatures drop what they carry

Those of the wilderness's own, such as bandits in ambush, leave the weapons, armour, potions and coins they were made with when they die, as a site's do. This adds loot to the wilderness.

## 2026-12-25: A site's levels are made once per entry, not kept

Going into a site makes each level it needs once, shared by everything that looks at it (`MadeLevels`), then lets them go. They aren't kept with the visit, which would cost the server memory for every player for no gain once inside. A test counts the levels made on going into a castle.

## 2026-12-25: What a server keeps when it stops, and of whom

- A player's own server stops when they quit, whoever else is playing: the others are saved and told that it is going offline.
- A guest is saved only once they make a character, so looking at a server leaves nothing on it.
- A character whose save is lost or broken comes off its account (the broken file is put aside, not deleted). It used to hold its place unseen, which left a guest with nothing to play.
- Let's Encrypt's certificates keep one key as they are renewed, as players may only accept a server with the key they know.

## 2026-12-25: Dark gates on the server (Claude's choices, for the owner to check)

- **One rune for each relighting, per character**, however often they cross in its hour: "gains one" (decision 10). Which gates taught them is kept, so logging out changes nothing. A winner can learn too.
- **A dark gate in the Hall can be stood on.** Refusing the step would jerk the player back; instead they stand there and are told it is dark, once until they step off.
- **The group counts members who are logged out**, by whether they had won when last seen, so nobody gets past by having a friend log out.
- **The server's secret is its own file** (`gate-secret.ron`). Lost, a new one is made; damaged, the server won't start, since a new one would quietly change every planet's dark gate and, later, the key beyond the Hall. The relightings (`gates.ron`) matter less, so a damaged file is put aside and started again.
- **A planet with fewer than 8 gates found** (all of 360 tried had 8) may have none dark at times: the dark one is then a gate it lacks, whose Hall side stays dark. Finding out from the Hall would mean making every planet in sight.
- **Relighting and moving the gates' clock need a permission only Owners and Admins have**, as they change every player's world. Has Won doesn't.

## 2026-12-25: Void guards and relighting (Claude's choices, for the owner to check)

- **Who guards:** Human, Elf, Dwarf, Halfling, Goblin, Kobold, Orc, Lizardfolk, Wolf, Wild Dog or Hyena in a group; Bear, Boar, Leopard, Tiger or Minotaur alone. Not only kinds that live on that planet: they come out of the gate.
- **How many:** a boss and 1 more for one player, 3 for two, 4 for three, up to 10; a lone boss has company only from the second player on. The boss is Common for one player, Uncommon from two and Rare from four.
- **Those already there don't grow in level** as more players come: more come out of the gate, unseen. None leave as players do.
- **Checked in the arena** with bots of 40% skill: one alone wins about three fights in four, losing a fifth to a third of their Health in most; three together win nearly all against the bigger group. Jackals and lynxes were left out for running away. Badly hurt guards may flee, as others of their kind do, and go back.
- **Someone escorted counts for nothing** as fights scale, being no help.
- **Relighting makes no noise** and can be done in a fight, since any harm stops it. Winners can do it too.
- **While a gate recovers its guards stay,** but none that fell comes back.
- **Guards have no bows, slings, arrows or bottles,** as all they carry is destroyed.
- **A shot lodged in a void creature falls to the ground** instead of being lost with it.

## 2026-12-25: Dark gates' look (Claude's choices, for the owner to check)

The burning from the mithril outwards is the owner's.

- **Veins turn to metal again only at the moment of being restored.** Until then a recovering gate's veins stay black cracks, so the last step shows.
- **The restored moment lasts 6 seconds,** and only for a player who has had the gate in sight for 2. A gate that goes dark in sight burns over 8 seconds. One just come upon is drawn as it is.
- **A dark gate on a planet lights 3 cells, not 8,** and grows back with its water; on the world map its glow dims the same way.
- **Burn marks are only on planets,** as the Hall's floor is marble and nobody has fought there.
- **A winner's water stays whole** while a gate recovers too, not only while it is dark.
- **The maps show a gate as broken only while the server tells the client of it** (near the player). Farther ones look whole: the client can't know.
