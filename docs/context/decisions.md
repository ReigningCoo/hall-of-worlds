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

## 2026-12-25: Dark gates' look (Claude's choices, for the owner to check)

The burning from the mithril outwards is the owner's.

- **Veins turn to metal again only at the moment of being restored.** Until then a recovering gate's veins stay black cracks, so the last step shows.
- **The restored moment lasts 6 seconds,** and only for a player who has had the gate in sight for 2. A gate that goes dark in sight burns over 8 seconds. One just come upon is drawn as it is.
- **A dark gate on a planet lights 3 cells, not 8,** and grows back with its water; on the world map its glow dims the same way.
- **Burn marks are only on planets,** as the Hall's floor is marble and nobody has fought there.
- **A winner's water stays whole** while a gate recovers too, not only while it is dark.
- **The maps show a gate as broken only while the server tells the client of it** (near the player). Farther ones look whole: the client can't know.

## 2026-12-25: What dying, stopping and coming back do to time owed (Claude, to check)

- Dying ends a drunken collapse, though not the drink: a character comes back able to move.
- An order for a craft sent while a run of the same craft is under way isn't taken. The run under way finishes as it was ordered.
- A shot winding up comes to nothing if a different weapon is held when it would be loosed.
- Putting something on a bench, rack or chest takes the time that putting it down does.
- A crafting panel's Stop works before the run has begun, and the panel waits for as long as the player still owes time.

## 2026-12-25: Moving (Claude's choices, to check)

- Someone left in deep water or over a hole gets out by themselves, at half the pace on top of wading (first guess), instead of being put on the side. Going out over the last cell is part of it, no longer a jump.
- A journey clicked from there goes out over whichever side, up to 40 cells off, makes the whole way quickest, so not onto an islet with no way on. If the place clicked can't be reached, it goes to the reachable ground nearest it.
- A walk that brushes under 8 units of a trapped cell's corner doesn't count as going into it.
- A developer's teleport sets off no traps, so they can still be placed and looked at.

## 2026-12-25: Companions, from the playtest (Claude's choices, to check)

- An invite accepted by someone whose hirelings don't fit in the group is dropped, and both are told the group is full. They can be invited again.
- A pet never grows younger: the furthest it has grown is saved with it, as each world has its own time.
- A pet for sale weighs what its animal does. Nothing goes by it: a pet is never carried.
- The Repair panel with a hireling chosen goes by their own tools and skills, but Repair can still be pressed while it says something is missing, as they may also use what is in their owner's chest at the inn or on a bench they face.

## 2026-12-25: Traps and what is seen of them and of spells (Claude's choices, to check)

- A trap going off, and a spell, is told only to players who can see some of it, and to the spell's caster. Fire or gas still there when somebody comes to see it is shown to them then, silently. A Light's glow and a spell's fog are still told to everyone on the level, as they last.
- A trap's explosion out of sight makes no sound. Making it heard would have to go by the noise rules, and would alert mobs too.
- A trap one player sets off catches the other players there in the same tick.
- A lever, lock or hole can only be worked by a player who has found it, or whose trap it is. A puzzle's parts can be flipped by anyone, as before.
- An arrow trap with nobody to aim at shoots straight out from its wall. One in a door or chest keeps its arrows.
- Two parts of trap puzzles are never set in the same wall, in places entered from now on.
- In the wilderness no trap can be set on the edge of a place set into it.
- The rope of a net or lasso is only drawn to people in sight, and to the player once they have loosed something themselves.

## 2026-12-25: Typing, the pointer and connecting again (Claude's choices, to check)

- A player who chose to go in as a guest goes in as a guest again on connecting again, rather than being asked.
- While the connection is lost, everything in play, dialogs and the full map too, is behind the loading screen and the menu. Opening the menu then closes the full map; without it, the map is still open on coming back. On a first connection the menu stays shut, as before.
- Logging out while the connection is lost leaves that server, as logging out in play does.
- A grid of things on the ground is at most 255 rows, which is 85 logs. What there is no room for is counted under it ("And 5 more, with no room to show them") and comes into view as things are taken.
- Letting go of a held press where it was pressed leaves the menu of choices open even if a choice is there, as one is near the window's edges.
- The list of group members down the left had the effect bar's fault too (a strip across the window took clicks), and was mended with it.

## 2026-12-25: Memory in the inn (Claude's choices, to check)

- A creature's model is dropped once nothing has shown it for a minute, so coming back after longer builds it again. Item pictures are still kept for good, as they would blink when a panel opens.
- A smooth body's corners are shared between its triangles, which changes nothing seen.

## 2026-12-25: Creatures on screen, and fights heard out of sight (Claude's choices, to check)

- A blow is heard once, as its wind-up begins, by mobs and by players who can't see it. Mobs have one chance to hear each blow rather than one every moment it is wound up.
- Felling, splitting kindling, smithing, woodwork and repairing are heard once each time they are begun, about as far as a blow, with no marker, as for all crafting. Other crafts, and drawing a bow, make no noise; a shot is heard as it leaves.
- Shots are told to whoever sees some of their way, as spells are, and to the shooter.
- A creature off the screen, its shadow too, isn't posed, but its stride and actions go on, so it is right the moment it is seen. Bodies lie as they fell without being posed again.
- A castrated or young animal's horns and coat are the nearer adult's kind, at a length between the two.
- Antelope, bison and elk kick with their hooves.

## 2026-12-25: Switching character or server (Claude's choices, to check)

- What a client keeps is told apart by whether the connection, the character or the whole game being played is over. Connecting again as the same character keeps the spell being designed, the crafting panels' choices and debug tools still allowed; another character starts all of these afresh, with those panels closed.
- Debug toggles and ways of clicking go off on going back to the startup menu, and on joining anywhere that doesn't allow them.
- Losing the connection takes away what only the server could answer: a trade request, a group invite, naming a pet (it keeps the name it came with) and the pressing and fermenting dialogs.
- Moving to another world turns Sneak, Search and Detect Traps off.
