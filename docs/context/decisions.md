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

Players 4 blocks (256 cells) apart or nearer are in one live area, which grows to hold them all, where each used to have their own unless they stood in the middle of another's. Two areas can't both hold a block, so with one each, some of the land round a player had no creatures in it for them. An area's players may be at most 6 blocks across (5 to come together, so stepping to and fro at the edge changes nothing), as its level is made whole; a crowd spread wider has several, and still sees each other. It is cut where its players stand furthest apart, and each block goes to the area of the player nearest it, so up to three players always have every creature round them. Four or more standing in a long line may still have creatures just past the cut that they can't see. Spells, shots and nets under way go on as areas join and part.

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

## 2026-12-25: What stock and half-made things are worth

Ingots, cloth, leather, planks and the rest of stock are valued with the few minutes of labour their own rows give, and a work piece with half an item's, as was meant: a Common kilogram of iron is 19 copper. Shops restock them a little sooner by the same figures.

## 2026-12-25: A ready jewellery blank is worked again only by a new tool

A blank worked further without finishing it takes only tools it hasn't had, each once, so a piece made in several goes is no better than one made in one. Finishing it may use any of them again. Blanks cast together each keep only their own row's work.

## 2026-12-25: Amounts, stacks and trades (Claude's choices, for the owner to check)

- **A step takes at most 5 litres of the water faced**, well over what any dish needs, and a dish's servings count its water only up to four times its food's weight: more makes larger servings, not more of them.
- **Each of a stack goes into a dish at its own weight and quality**, where all used to count as the top one.
- **What there is no ground for goes into the receive box**, such as something that doesn't fit on the world map or in the Hall. It used to be lost. A notice says so.
- **A drink's open time only travels** (owner: it goes with it when poured). It doesn't grow in a vessel or bottle, water has none, and bottles stacked take the longest.
- **Repeated tools count once for quality** (owner), in food made before too. A join keeps its extra half, once for each tool used. The chance still counts every step.
- **Only what your own hireling would keep counts as given**, for what it lets you take in return.

## 2026-12-25: Crafts and food in ordinary play (Claude's choices, for the owner to check)

- **Meat, organs, fat and bones go into cooking by the gram**, in recipes and on the panel (a drop is 500 g of meat, 100 g of the rest). A recipe used to ask for whole cuts, which weigh anything. Older recipes' cuts are read as those weights.
- **Resting raises a dish one step at most and spoiling lowers it one** (owner). A ferment that turned without a culture and food that has begun to decay count as spoiling, and both together cancel out.
- **Curd is a fifth of its milk's weight**, the rest whey. Dough and grain keep water up to their own weight when it is drained, and a stock keeps all of it.
- **A very rare fungus weighs a third of a rare one in daylight**, where it could never come up.
- **A smith's weapon keeps the size asked for:** limits that size can't meet are refused before any metal is spent.
- **A deadly poison isn't replaced by a milder dose of the same**, such as a second death cap's false recovery.
- **An emptied cask keeps its toast.**

## 2026-12-25: What things are made of (Claude's choices, for the owner to check)

- **A garment is the usual make its cloth was weighed for**, however fine it comes out. Plated belts, gold thread and trailing tunics come only when the design asks for them: before, a fine roll could add them with nothing given for them.
- **A design a poor piece can't hold is refused before anything is taken**, such as five settings on a Poor silver ring. It is judged at the least quality it could come out at, though luck might have made it better.
- **A smith's weapon asked for within limits but at no size is Medium**, so limits never make it another kind.
- **A coat's skirt matters more than its construction, and both more than its material,** where a style can't give all three.
- **Mail under plate weighs as the plate's metal**, or as steel under what isn't metal.
- **"Dragon Scale Coat", "Dragon Scale Half Armour", "Dragon Scale Full Armour":** a dragon scale set of scales says "Scale" once.
- **Work with no tool of your own at a Loom or Spinning Wheel** wears nothing, and neither does a tool no better than the bench.

## 2026-12-25: Items, armour and bonuses (Claude's choices, for the owner to check)

- A weapon with its head at the side (an axe, some polearms) reaches as far as its haft, not haft and edge together, as blunt weapons already did. It also counts as shorter for how slow it is to swing. A spike on top isn't counted.
- Footwear's and clothes' Speed, light and Darkvision fade as they wear, like their other good bonuses. What they ask of their wearer still doesn't change those three.
- Taking less harm is a good bonus, so it shrinks on someone who doesn't meet what the item asks.
- Yeast in a chest or wardrobe weakens by real time, as on the ground. Yeast already lying in one starts from when it is next looked at.

## 2026-12-25: Quests and their words (Claude's choices, for the owner to check)

- **A boss's step names it**: "Slay the orc Skarnak the Grey", not the creatures round it.
- **The wilds round a town are "just outside town"**, not "in town".
- **Whoever a quest brought home stays home** in the chain's later stories, pets too. Someone told of as dead or gone for good is never the one to walk home later: that is another relative.
- **Each of a town's hidden ways down has a map chunk of its own.** Two share one only if there is no other land for it.
- **The cook hands over the eggs, water and scroll once.** Taking the quest again teaches the recipe without another scroll.
- **A hireling is hired from the day's board they were seen on.** Once the day has changed they have gone.
- **Quest items can't be put in chests or other furniture.**
- **In The Way Inn the Quest Log is that of the world the character came from**, and quests can be given up from there.

## 2026-12-25: Crafting panels (Claude's choices, for the owner to check)

- **The count's most is worked out run by run**, each rolled from the pieces then left as the server will, where it was guessed from the first run alone.
- **A run shows what it really made.** Each run of several is rolled anew, so a later one may be another make than Start showed.
- **An effect stays in a spell when taking it out would join the ones either side past nine**, as nothing holds more than nine in a row.
- **Another kind in a design's dropdowns keeps every option it can still have.**
- **Recipes name a fungus only as far as the reader knows it**, on the grid, in the written steps and as a ghost on the panel.
- **A hireling is asked for a Dye once**, however many stacks of it are on the row: any of its own bottles of it will do.

## 2026-12-25: Debug menu and build tools (Claude's choices, for the owner to check)

- **Save Area is shown only in single player**, as no other server saves one. Dev Area is still offered where it is allowed, with no Saved Areas in its list.
- **An arena scene with only a watcher runs until its tested mobs are all dead or time is up**, as it always has: a hunt that moves away from the watcher isn't over.

## 2026-12-25: Dark gates' look (Claude's choices, for the owner to check)

The burning from the mithril outwards is the owner's.

- **Veins turn to metal again only at the moment of being restored.** Until then a recovering gate's veins stay black cracks, so the last step shows.
- **The restored moment lasts 6 seconds,** and only for a player who has had the gate in sight for 2. A gate that goes dark in sight burns over 8 seconds. One just come upon is drawn as it is.
- **A dark gate on a planet lights 3 cells, not 8,** and grows back with its water; on the world map its glow dims the same way.
- **Burn marks are only on planets,** as the Hall's floor is marble and nobody has fought there.
- **A winner's water stays whole** while a gate recovers too, not only while it is dark.
- **The maps show a gate as broken only while the server tells the client of it** (near the player). Farther ones look whole: the client can't know.

## 2026-12-25: Worlds' own secrets (Claude's choices, for the owner to check)

That hidden places depend on a secret each server keeps is the owner's ([foundations](design/foundations.md)).

- **One secret a world, in its own `world.ron`,** not one for the server: a world's folder moved to another server keeps its places, and it stays apart from the dark gates' secret.
- **A planet's roster goes by it too,** as it always came from the pois' seed, so which creatures live on a planet differs between servers. Its set items don't: those come from the planet's seed, which players may find out.
- **Worlds with a secret are saved in format 5, others still in 4,** so an older server refuses only the worlds it would harm.

## 2026-12-25: An escort is left where their quester died

As dying now takes a character off the planet, someone they were bringing home stays behind where the character left the world map, as when stepping into the Hall, and joins them again there. Their patience runs on meanwhile.

## 2026-12-25: Asking Garrick about the broken gates (Claude's choices, for the owner to check)

That the first sight of a dark gate adds a quest to talk to Garrick is the owner's ([endgame](endgame.md)).

- **Seen means plainly in view,** by the server's own sight: within 16 tiles and in their field of view in the Hall, a cell they see in the wilderness, or within 40 points on the world map. A recovering gate doesn't count, nor any to someone who can go through it.
- **It stands beside the tutorial,** which it neither waits for nor stops, and Garrick speaks of it first. It is followed by itself only when nothing else is being followed and no tutorial quest is under way.
- **Talking to him completes it.** He walks about while he is being read, so there is no Complete to press.
- **Given up, it comes back** with the next dark gate seen after leaving the inn. Once he has been asked, never.
- **Garrick says nothing of dark gates to someone who hasn't seen one,** and there is no reward.
- **The way back is a dot on a planet's maps,** the nearest gate that lets them through, but only words in the Hall, as the way in is to be noticed there.
- **What he said stays in the Quest Log** once it is done, to read again.

## 2026-12-25: The Astrolabe (Claude's choices, for the owner to check)

What it is and does is the owner's ([The Way Inn](design/way-inn.md#the-astrolabe)).

- **The last thing to happen sets it:** a gate gone through, or dying. A choice made on it later will be one more, so going through a gate after choosing changes it again.
- **Coming in from the Hall no longer leads back to where one stepped off,** but across from the last gate gone through. Only a character who has been through none comes out where they went in.
- **A gate gone dark stays on it,** and still lets one out opposite: moving it by itself would hide why.
- **Going out and in again without using a gate changes nothing.**
- **A winner's crystal** is cracked round a clear planet, as the gate itself is burnt stone round good water.
- **The planet has no gates marked** and its clouds are only for looks; its pole is tipped towards the viewer.
- **It took the place of two of the foyer's three chests,** which couldn't be opened.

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

## 2026-12-25: Someone left behind by a World Gate is marked there

While someone escorted waits by the World Gate the player left the planet by, the world map marks that gate for their quest, on the land, on the maps and as the followed quest's dot, not the place they were first found.

## 2026-12-25: Water and rain move at one speed

The world map's water ripples at the same speed in any weather (a storm makes it rougher and greyer, not faster), and the clock moves rain and snow round by one usual fall everywhere. A speed that differs from place to place tears the pattern apart once the game has run for hours.

## 2026-12-25: Looks (Claude's choices, to check, except where marked)

- White edges (doors, stairs, furniture and bags behind something) dim with the light round the player (owner). Creatures' colours don't.
- Every cloak is green wool, to the calf. A cloak has no form of its own, so what it was made from doesn't show.
- Clouds on the world map have soft edges in place of square blocks, and figures there take some of the sky's light on their sides.
- On Low, fog dims light but doesn't glow with it.
- Outside, banks are drawn sloping where the water's cells go in steps. Which cells are wet is unchanged.
- Driders and scorpion men die dropping onto their bellies.
- Quick move, or a double click, on something on the ground puts it on when there is no room in the pack and it can be worn.
- Reduce Motion stills the water in every gate, whole or broken.
- A mill's whole cone is drawn up to its point, not cut by the edge of sight, as other roofs are.

## 2026-12-25: Small things from the playtest (Claude's choices, to check, except where marked)

- A cellar quest's button reads "Accept and go down" (owner).
- Animals with nothing to butcher, such as eagles and giant ants, leave a body for a minute, whether or not they had anything on them.
- Swimming creatures lie in the water rather than walking on its bed.
- Damage numbers for one creature rise in columns side by side instead of on top of each other.
- Quick move, or a double click, with a chest or other furniture open goes between it and the pack, before any open bag.
- What is picked is told as "Picked 3 × Mesquite pod", with no plural worked out.
- Chances of success are shown as at most 100%.
- What is dropped on the Jewellery design's space goes into the first step's next free box.
- A craft's panel comes in front of the Character panel that opens with it.
- The inn's folk may be a cell further off for the server than for the client, as they may have walked on.
- A popup shown by pointing closes when the mouse leaves the window.
- Chat tabs that don't fit on one row go onto more.
- The full map closes when the player is killed.
- The cook's quest says a Range or a Hearth, as the inn's kitchen has both.
- A server of the same version but another build is refused as an older or newer build of it.

## 2026-12-25: Furniture, plants and the wilderness redrawn (Claude's choices, to check)

- Only a click on a ripe plant, or Pick in the menu of choices, picks it. Walk here, or any other journey that ends there, doesn't.
- A campfire's light shows before the fire itself has been seen, as candles' does.
- The whole wilderness is drawn with one stone and one floor, on every planet, so they don't change as the player walks.
- Remembered Places on Hide and Dim also applies to what is drawn as models: beds, chests, hangings, tools, bottles, trees, fungi and known traps.

## 2026-12-25: Controls and panels (Claude's choices, to check)

- A text box with no limit of its own holds 1,000 characters, or 20,000 over several lines. The certificate box holds 20,000.
- A key box waiting for a key stops waiting when the player goes to another window.
- An open Butcher panel no longer counts as playing: with nothing else done, playtime stops and the idle are sent away as usual.
- A finger that lands on a slider moves only that slider until it lifts, and the page doesn't scroll with it.
- The menu of choices opened on a building's door, or the quest sign over it, is about that door and the ground in front of it.
- Closing the trade window before the server has answered calls the trade off.
- Identify picked while a spell is going waits for it to end; moving forgets it.

## 2026-12-25: Settings, logging in and connecting (Claude's choices, to check)

- Preferences that can't be read are kept as `client.unreadable.ron` before a change saves over them (one copy, the latest), and the game starts with the defaults.
- A server not heard for 30 seconds, or that doesn't answer for 15 while connecting, is given up on and tried again. 30 seconds is what the server gives a client.
- Link Discord stays while the player is linking it in the browser, to press again if the page was closed. Change User and Link Discord can also be pressed with no characters yet.
- The game opens one page in the browser for each login or link the player asks for, and no others.
- After a tap, the pointer goes back to the mouse as soon as the mouse is moved or clicked.
- A Display mode or Resolution waiting for Apply stays when other Graphics settings change, and is dropped when Settings is opened again.
- Full Screen's keys pressed for a waiting key box in Controls don't switch the window.
- Environment variables that aren't valid text are left out.

## 2026-12-25: Work done every frame, and memory (Claude's choices, to check)

- The glow of magical, blessed and cursed things stands still while the game is paused, as fog, rain and water do.
- Pois' pictures on the maps are drawn at a few sizes and shrunk to the size shown, so zooming in and out doesn't draw them over and over. Once kept pictures pass 24 MB, those not on the map are forgotten.
- The world map keeps up to 256 pois' models before forgetting those not in reach.
- Native builds take graphics memory in small blocks (`MemoryHints::MemoryUsage`). Measured in The Way Inn: about 1 GB less, at the same speed. Memory still isn't given back on leaving.

## 2026-12-25: Choosing on the Astrolabe (Claude's choices, for the owner to check)

What the panel does is the owner's ([The Way Inn](design/way-inn.md#the-astrolabe)).

- **A planet chosen in the crystal goes to its first gate,** the one whose runes are the planet's name.
- **The hands turn round the planet shown,** even one reached by its runes and never visited. From an address that is no gate's they turn from the last gate.
- **The inn's door is refused once** with an address that is no gate's, and the last gate is put back, so nobody has to go back to the Astrolabe to get out.
- **The Down key and its button open the panel** beside the Astrolabe, as Down relights a dark gate beside one.
- **A refusal never says why.** The client greys what it knows can't be done, so one is only seen when the two disagree.
- **What trying addresses tells:** whether each is a gate, which planet it is on and whether that gate is broken, for addresses the player can already make from runes they know. It tells nothing of the address beyond the Hall.

## 2026-12-25: Where Hard's things go when there is nowhere to leave them (Claude's choices, to check)

- Dying on Hard on the world map, in the Hall or anywhere in The Way Inn puts what is dropped away in the character's own room, as the endgame's final battle will (owner), rather than in the receive box or in the wilderness at that point. Dying in their own room leaves no body there. Ironman is unchanged.

## 2026-12-25: Crafts and combat (Claude's choices, to check)

- Clothes, armour, shields and weapons are weighed, and use material, at the size of whoever makes them, unless the design names a size.
- Several dyes in one bath keep the proportions of the bottles put in: five blue and one red for a bath of four are three blue to one red. A single dye still uses the first bottles first.
- Wood lying in reach counts for everything made at the Workbench, arrows too, and is shared so that no space goes short while another has plenty.
- What matures while it is put down (yoghurt, koji, cheese) starts to decay when it is ready, not when it was put down.
- In a stack of tools the best one is used, so a worn or broken top doesn't spoil the rest, and each tool of a stack is listed and cleaned by itself.
- Fog and steam stop no shot, missile or beam, as they thin only sight and hearing. A target must still be seen to be chosen, and automatic shots wait for one that can be.
- A campfire can be lit in one's own room at the inn, and is seen only there.
- Bleeding goes at the same rate at any skill over the gate. Traps' wounds keep their own rate.

## 2026-12-25: Spells (Claude's choices, to check)

- A spell saved with Self on a Touch, Missile or Beam, now refused (owner), is kept in the book and on the bar but can't be cast until it is changed. Deleting it would lose the player's design, and dropping its Self would aim it at someone else. One on a scroll can't be learnt.
- A Point after the first step that finds nobody ends the spell. Its effects used to land on the caster. What came before it stands, and so does the Mana paid.
- A paralysis dispelled or cut short gives back the time still owed for it, to players and creatures alike. Being let go of a net or a trap is unchanged.
- At most 200 missiles of a step are drawn, as wheres are. The rest fly and hit unseen.

## 2026-12-25: Companions, bodies and loot (Claude's choices, to check)

- A gift's worth that comes to less than a point of morale is kept towards the next. A single tiny gift no longer raises it by a whole point.
- The share owed at a dismissal is paid as a wage is: a hireling kept at the inn takes it from the room's chest first, else it comes from the coins carried.
- What companions carry decays while their owner plays, wherever they are. Something rotted that finds no room falls at the owner's feet, or is thrown away by one resting at the inn. Wear of clothes and lantern oil aren't counted for them yet.
- An animal tamed drops what it carried and what was stuck in it where it stands.
- Arrows and thrown things that hit a companion fall to the ground instead of staying in it.
- Someone else's companion can't be traded with or given things by hand.
- A creature the ice thaws under makes for the nearest side before anything else, and rests there if it was at rest.
- What a mob no save keeps (a split-off half, a quest's extra) had picked up lies on the ground once its level is let go of.
- A body or bag left past the planet's seam lies at its place round the planet, where players walk to.

## 2026-12-25: The address beyond the Hall, and groups at mixed stages (Claude's choices, for the owner to check)

- **The longer address is offered at 8 known runes**, whichever they are. Offering it only to those who know the key's own eight would tell them so.
- **Five tries, then one each 10 minutes** of the character's server's time. Someone who somehow knew which eight runes would still need months to go through their orders.
- **What answers:** gold rings coming out of a small light in the black crystal, and "Something answers, from somewhere beyond the Hall. The way there isn't open yet, so you leave the inn as before."
- **A winner held back by a group mate sees gates as broken as they do**, on the maps and in the Astrolabe too, and is told as soon as that changes.
- **A winner exploring at a dark gate where guards are about for someone else** arrives 30 cells off, as others do.
- **Dial the Key** (debug menu) has the Astrolabe answer without setting or showing the key, for Owners and Admins only.

## 2026-12-25: The Way Inn's own things (Claude's choices, for the owner to check)

- **Any of the inn's in a mix makes all of it the inn's**, however little.
- **Ash** from the inn's hearths goes by what was cooked: with one's own ingredients it is one's own.
- **The deposit is what the vessel alone cost**, in whole copper. Haggling the price down lowers it by the same share, and a tip doesn't raise it.
- **A deposit goes no further than a shop:** a vessel sold to a town's shop has none after. Traded between players it keeps it.
- **The inn's staff stand still** for 8 seconds when talked to, and barkeeps and waiters while traded with and 2 seconds after.

## 2026-12-25: Companions and groups (Claude's choices, to check)

- A pet has a hireling's leash on Follow and Guard me, but none while it guards a spot or is out scouting. One following a scent gives up once it is itself that far from its owner. Someone escorted has no leash, as before.
- A trap puzzle's first solving is the puzzle's, not each player's: one somebody else has solved is no deed.
- A companion that can't open doors takes no notice of a door's trap. One whose only way is through a trapped door waits at it.
- In the smallest room, with both beds kept, the cell before the chest is the only one left, so one more companion still waits there.
- The Group panel's count is what the limit counts: members, their hirelings and invites.

## 2026-12-25: The server's leftovers (Claude's choices, to check)

- One address may have four times as many connections open as players (400 by default), half of all the server takes. `HOW_ADDRESS_CONNECTION_LIMIT` sets both, rather than a setting for each. A wider IPv6 network gets no more connections than one address, though it may have more players.
- A trap safety's key is only carried by a creature that can be reached from the way into its level. Where traps go hasn't changed. Traps already placed stay as they are.
- A paralysis laid again over one still lasting is given back whole when it is dispelled.

## 2026-12-25: Crafts' leftovers (Claude's choices, to check)

- The servings of a dish share the labour of the cooking that made them, which is six minutes' (a tenth of the usual hour, as for all food). Each bowl of a big pot used to count the whole of it. A dish cooked before this keeps its old worth, and doesn't stack with new ones.
- Stations' settings are part of the chain's metal. A chain cast on its own for stations, with no number asked, is cast for seven, so any number of gems can be set later. A chain cast before this is a few grams short for stations, but can be finished as anything lighter.

## 2026-12-25: Fighting, spells and quests (Claude's choices, to check)

- Harming with a spell counts as fighting whenever it lands on someone else, however little of it gets through, as a blocked blow does. A spell's poison counts as it is laid, not for as long as it lasts. Harming only yourself changes nothing new. Curses, paralysis, knocking about and draining Mana aren't fighting by themselves.
- A vacuum pulls towards where whoever its where came from is now: the caster, or for a later where the creature the one before hit. From a spot with nobody on it, it stops at the spot. Cast on yourself alone it is still a hop back.
- Abandon is refused in a fight in a group mate's copy of the quest's dungeon too. The reason is a notice at the top of the window. Anywhere else it works as before, fighting or not.

## 2026-12-25: Arrow traps and nets (Claude's choices, to check)

- An arrow trap takes arrows from anywhere they are carried, the quiver too: whole ones before broken, then the smallest stack first, as shooting does. It keeps the very arrows put in, so their heads count, and those not shot come back when it is disarmed. An empty one can't be refilled where it is: disarm it and set it again.
- Nets now hold a second at a time, as lassos do, for as long in all as before. A creature let go of early is free within a second.
- Nets and lassos also drop where their creature stands when players are sent away or the server stops. Things still in the air when their thrower disconnects are lost, as before.

## 2026-12-25: Coins, steel and padding (Claude's choices, to check)

- Locked coins lying in the inn room's chest aren't spent on a kept hireling's wage or share either. With only locked coins left a wage is missed, and a share owed holds up a dismissal, until some are unlocked. Only a coin's own lock counts: unlocked coins in a locked bag are spent.
- The remainder of a blow's wear is kept for everything that strikes or parries and is no harder than steel, so iron and bronze wear a little faster than when each blow was rounded down. Mithril and adamantine still never wear on creatures without armour. Up to a hundredth of a percent owed is forgotten when a player leaves.
- Padding's layers were never kept on an item, so nothing saved changes. Its design now says "quilted", with no layers.

## 2026-12-25: Older faults (Claude's choices, to check)

- Esc on any question in play (Dismiss, Destroy quest item, Press Juice, a craft's, a group's or a trade's asking) is the same as a press outside it: the safe answer, so a group or a trade is refused. The killed requesters aren't closed by it: Esc still opens the menu over them.
- Settings is 640 wide where the window has the room, and half the window when that is wider.
- The Backpack's picture: a leather sack with a dark flap, two brass-buckled straps and a rolled blanket on top.
- A rug is never placed where any of it would be on stairs or their opening, so a few rooms lose their rug or have it elsewhere.
- Forget Map in the debug menu also forgets the bags remembered on that level.
- What is remembered as a model of its own (trees, fungi, decor, benches' tools, casks, bottles, known traps) is drawn in sepia at the same share of its own lightness as remembered ground and walls (`MEMORY_SHADE`, 0.3); bags keep a little less (0.22). Out in the open they all darken with the sky's light too, as remembered ground does, so at night nothing remembered is brighter than what is in sight.

## 2026-12-25: The client's leftovers (Claude's choices, to check)

- Swimming out of one's depth in one line ends at the first ground met: a line may not cross an islet and go on into the water, as nobody may step in from the islet. Routes go round.
- Water frozen by a spell is drawn with snow's picture tinted blue, the same everywhere, not the place's own floor.
- The client asks only its own built-in server to allow Server Options' difficulties, never one it joins, even where the player's role may set them there.

## 2026-12-25: First clothes for every people (Claude's choices, for the owner to check)

All Common, in the wearer's size, and theirs to keep. What isn't said (the cut, and the cloth where none is named) is rolled, but every shirt ends at the hip: longer ones hung out over the trousers.

- **Human** (as before, but for the shirt's length): shirt, braies, trousers, shoes, of any cloth and colour.
- **Halfling:** white linen shirt, braies, brown wool trousers, yellow wool vest, plain leather sandals.
- **Dwarf:** undyed linen shirt, braies, black wool trousers, brown leather vest, black leather boots.
- **Elf:** white linen shirt, braies, brown wool hose, green linen tunic, plain leather shoes.
- **Orc:** loincloth, brown wool trousers, black leather vest, brown leather boots.
- **Goblin:** loincloth, brown linen trousers, undyed hemp tunic, green wool hood, brown leather shoes.
- **Kobold:** loincloth, red wool skirt, brown leather vest. No footwear fits.
- **Lizardfolk:** loincloth, green linen skirt, undyed linen shawl. No footwear fits.
- **Minotaur:** loincloth, brown wool skirt, red wool tunic. No footwear fits.
- **Birdfolk:** loincloth, undyed linen trousers, blue wool vest. No footwear fits, nor sleeves.

## 2026-12-25: More dropdowns when writing a craft's draft (Claude's choices, for the owner to check)

- **A choice is offered only where one of the craft's tools decides it**, and names that tool ("Any toe (Round Knife)").
- **A mail, scale or plate coat's own choices wait** until how it is made is chosen.
- **Patterns, Templates and Designs offer only what their craft makes:** its constructions of armour, and in the first two its metals or leathers, and no felted boots. Before, they offered some that could never be made.

## 2026-12-25: Pouches, lit hearths, snares and failed runs (Claude's choices, for the owner to check)

- **Whole fired benches burn, fireplaces only at their fire.** A lit hearth, forge, furnace or kiln burns over all its cells. Campfires don't burn whoever stands on them yet.
- **A burn is 1 Health on arriving and each second after**, as a flaming trap. The inn's folk and anyone floating or flying are spared.
- **A lit hearth can still be walked onto on purpose:** only found routes keep off it.
- **Jaw traps keep their catch as snares do:** alive for a day, then dead, going when the trap does.
- **A live catch is butchered as a dead one is**, taking the first part killing it. Scavengers leave it until it is dead.
- **Half of one is nothing:** a failed firing still loses its one piece of Greenware.

## 2026-12-26: Sounds for weather, fires, spells, weapons, voices and water (Claude's choices, for the owner to check by ear)

- **One sound a group of spells:** elements have their own, harmful effects share one, helpful ones another, strange ones (teleport, void, illusion) a third. How a spell is sent has none, as it would play over its effect.
- **Every creature dies and calls with the same few voices,** as there is one key for all.
- **The wind is evened out,** so that it never fades to nothing for long.

## 2026-12-26: Learning runes as hidden skills (Claude's choices, for the owner to check)

The rules are the owner's, in [characters](design/characters.md) and [worlds](design/worlds.md). What they left open:

- **A gate whose runes are all known still gives its points**, to each of them, with no notice, as nothing new is learned.
- **A rune twice in an address** gains its 5 points once.
- **Learn Skills in the debug menu leaves runes alone**, Clear Skills included: Know Every Rune is their tool.

## 2026-12-26: Rules of inscriptions (Claude's choices, for the owner to check)

The language and its numbers are the owner's design, in the [endgame](endgame.md). What it left open, none of it in the game yet:

- **An Ending may follow the Do at once if there is a When:** person, say, tell the writer. Only the Do is needed, so the With may be left out.
- **An address wins over a sentence** where a row of marks could be read as either.
- **A repeat breaks at the first mark that differs** from the first set.
- **The last use may cost more life than is left**, so that dirt and paper work once, as the table says.
- **A single set can be empowered in anything.** Repeats break a material whose whole life is less than one use: none in dirt, up to three of five runes in wood, any in cut stone.
- **How much longer than dirt a rune takes:** wood 3 times with a knife, 2 with a chisel, 1.5 with a hammer too; scratching stone 2, or 1.5 with an athame; cutting stone 6. So 60 seconds a rune in cut stone at 50%, and 30 at 100%.
- **Erasing paper takes 5 seconds, scratches 10, bare metal 30.**
- **A hammer for the chisel** is a Hammer or a Mallet, not a Sledgehammer.
- **Ink alone writes on parchment,** as for spell scrolls: there is no pen in the game.
- **Metal can't be written in by hand:** the design names no tool for it, so it waits for runes on loose things.

## 2026-12-26: The iOS simulator's app is for the Mac it is built on

`cargo xtask package-ios` makes it for Intel on an Intel Mac and for Apple silicon on Apple silicon, never both in one app: that would double a long build for something only tried on the spot. GitHub's runners are Apple silicon, so theirs is unchanged. `--simulator` leaves out the phone's app and never reads the signing secrets (owner).

## 2026-12-26: Drakes (dragons plan PR 1; Claude's first guesses, for the owner to check)

- **Colours are values:** each dragon colour is a set of values (hide, belly, bands, crest, horns, claws, eyes) in `sheet/dragon_coats.rs`, over the same model and markings (owner).
- **Lairs:** rock and natural caves from the third level down, a few in a hundred of who lives there. In the wilderness very rare, alone or a mother with her young, mostly high up, and only where no road is in the block and no town or World Gate within 3 chunks (`Place::Remote`).
- **The chase ends 16 cells from its home** (`keeps_lair`): twice a territorial mob's 8. Past it the drake stands guard rather than going to sleep.
- **Dragon scales are stock, by weight,** not a butchered part: they don't rot, join and divide as ingots do, and go straight to Smithing. A drake gives 2.5 kg, Butchery 50%.
- **Smithing dragon scales** asks 55% and Uncommon tools, one Swage step, and only for scale armour. They can't be welded, alloyed or quenched, and no shop sells them.
- **Numbers:** 500 kg, speed 130, Strength and Toughness 300, Agility 110, Intellect 30; females 6% bigger, males 4% smaller.
- **Odds:** in the arena a lone swordsman with 40% skill beats one 30 times in 30 in about 24 s, losing 64% of their Health (the worst moment, on average); against a bear about 20%.

## 2026-12-26: Breath (dragons plan PR 2; Claude's first guesses, for the owner to check)

The rules are in [mobs](design/mobs.md). Their numbers and what they left open:

- **Half of drakes have a breath,** each of the four as likely.
- **Times:** 1.5 seconds to draw it, whatever the creature's speed, 0.8 to recover, and 12 from one to the next.
- **The cone:** 5 cells from the mouth and 25° each side of its way.
- **Harm:** fire and poison a quarter of what the spells' effects would do at 30% skill with the creature's Toughness, cold 22%, steam 17%, as steam's own harm is more and cold may chill too.
- **A shield keeps off a share,** as much as it covers of its bearer from the side it guards, more with Defend. Shield and resistance together never take off more than 75%, unless resistance alone does.
- **Friends of the breather are spared,** and it won't breathe with any of its kind or friends in the cone. Neutral creatures in the way are caught.
- **Fire lights what a fire spell lights,** through the same code, and steam leaves the same cloud.
- **With Reduce Motion** a breath is still pictures filling its cone, which fade, instead of puffs flying; the throat glows as ever, as it is the warning.
- **Heard as a loud call** as it comes out. Its sounds are the game's roar and the spells' own.
- **Odds:** the arena's lone swordsman with 40% skill, who never steps aside, beats a drake 18 times in 30, against 30 in 30 before breath. The arena used to count a bot killed as the mob getting away.

## 2026-12-26: The logo, the name's font and link previews

- **The logo is the marble gate with a planet inside** (owner), with rounded corners except where a phone rounds them itself. Small sizes use simple drawings of it.
- **The name is in Almendra Bold, always as a picture** (owner): the font file stays out of the repository, its licence and credit go in. The old title font is gone.
- **The Hall stays behind choosing a character** as well as the startup menu, so it doesn't go and come back between them. It is freed once one is chosen.
- **Art and fonts must allow commercial use** (owner).
- **A link to anyone's server shows the public game's picture**, as a preview's address must be whole and the page doesn't know where it is served.
- **The preview is beside the page (`web/`), not in the game's assets,** so that native copies don't carry it.

## 2026-12-26: The dragon's body (dragons plan PR 3; Claude's first guesses, for the owner to check)

One kind in three forms, one form to a planet, is the owner's; the rules are in [mobs](design/mobs.md). Claude's:

- **Only the Dragon kind has forms:** not drakes, wyverns, wyrms and others to come. **Each form is as likely** (`DragonForm::WEIGHTS`). **Wingless dragons fly,** winding through the air. (owner, 2026-12-26: "Keep them", all three)
- **The debug menu's dragons keep the form their seed rolls,** whatever the planet's, so that all three can be looked at; those the world makes take the planet's.
- **Size:** about 6 metres long and 1.1 tonnes, `Size::Giant`; wings reaching 4 metres each, or 3.5 with two pairs. A male is a little smaller, with longer horns.
- **Eight colours:** red, green, black, white, blue, gold, bronze and copper, none telling its breath.
- **Every grown dragon breathes,** 7 cells far, with each of the four breaths as likely, at 50% skill.
- **Up for at most 5 seconds,** then on foot for at least 10 in a fight and 20 otherwise.
- **A wing can be struck** beside the flank under it, for as little harm as a bird's.
- **Odds:** a dragon beats the arena's lone swordsman with 40% skill 30 times in 30, in 13 to 24 seconds: it is for a group, or someone far more skilled.

## 2026-12-26: Dragons in the world (dragons plan PR 4; Claude's first guesses, for the owner to check)

The rules are in [mobs](design/mobs.md). Their numbers and what they left open:

- **Which caves:** grassy, earth, rock and ice caves of three levels or more, on planets that have dragons. Half of those with room for one have one, about one in ten, less those a hive or a quest's boss holds. It lies at least 20 cells from any stairs, with 3 by 3 clear cells round it.
- **In the wilds** from 600 metres up, more often the higher, and rarer than drakes. Never in a rainforest.
- **Always one alone, and grown.** Young dragons are only seen by Create Mob so far.
- **A hoard** is worth 9 to 24 gold in coins, in six heaps, with three to five good things, mostly Uncommon or Rare. A wild dragon that is killed and comes back has a new one.
- **A heap of 30 coins or more** looks like one wherever it lies, not like a bag.
- **Taking from a heap** is heard 4 cells off, 2 sneaking badly and half a cell sneaking perfectly, and half that by a sleeper. Beside it, a beginner sneaking wakes it with 59 steps in 100 and 36 handfuls in 100, a master with none.
- **Waking and sleeping** aren't saved: it is asleep whenever its level is made again.
- **A swoop** is 2.5 seconds high, drawing off to 5 cells, then up to 2.5 low. High up it is several times readier to breathe.
- **Odds** in the arena, 30 bouts each, none of the players in armour or stepping out of its breath: a group of four (two swordsmen, an archer and a caster) with 40% skill wins 26, in about 30 seconds, the worst hurt losing 61% of their Health on average; with 70% skill, 29. A lone swordsman with 100% skill wins none, as before, though in play one in legendary magical armour won in half a minute.

## 2026-12-26: The wyvern (dragons plan PR 5; Claude's first guesses, for the owner to check)

The rules are in [mobs](design/mobs.md). Two legs, wings for forelegs, the bite, the sting and no breath are the owner's. Claude's:

- **Size:** `Size::Huge`, 700 kg, about 5.5 metres long and 1.4 at the shoulder, wings reaching 4 metres each. Females are 6% bigger, males 4% smaller with longer horns.
- **Numbers:** speed 125, Strength 290, Toughness 260, Agility 120, Intellect 35.
- **It walks on its wrists,** with the long fingers of the wing folded back along its side, and folds its wings as it dies.
- **Four colours:** green, brown, grey and red, with the markings every dragon may have.
- **The sting's venom is the giant scorpion's.** It takes turns with the bite, and comes from the front, over its back.
- **Its venom stays as strong as it is** (owner, 2026-12-26, told that a lone master never won, before the figures were corrected: see the wyrm's odds): groups and companions are there to help, and magic, potions and runes defend against venom.
- **Where:** only in the wilds, from 600 metres up (`Place::Peaks`), as rare as drakes, alone or a mother with her young. No lairs in caves and no hoard.
- **It hunts** deer, elk, antelope, boar, goats, sheep, cattle, horses, hares and rabbits, by day, and gives up a chase as a drake does. Its call is a screech.
- **Its body** gives wyvern meat, a hide and 3.5 kg of dragon scales.
- **Odds** in the arena, 30 bouts each, nobody in armour: a group of four with 40% skill wins all 30, in about 19 seconds. A lone swordsman with 40% skill wins none; with 100%, 18 (corrected: see the wyrm's odds). They win 18 and 28 against a drake.

## 2026-12-26: The wyrm (dragons plan PR 6; Claude's first guesses, for the owner to check)

The rules are in [mobs](design/mobs.md). No legs, the bite and the coils, and no breath, flight or hoard are the owner's. Claude's:

- **Size:** `Size::Huge`, 2 tonnes, about 10 metres long and 0.7 thick. Females are 6% bigger, males 4% smaller with longer horns.
- **Numbers:** speed 90, Strength 330, Toughness 330, Agility 90, Intellect 30.
- **Four colours:** green, grey, black and gold, with the markings every dragon may have.
- **Its coils let go after 4 seconds** at most. By Strength alone they would hold a person for 20, and someone alone could then do almost nothing all fight.
- **How it moves:** slow, deep bends; drawn up close as it lies; its forebody reared for 6 seconds after any blow given or taken; wound round whoever it holds, its head over them. Dying it rears once more and comes down on its side. Clients are told that it holds someone (`EntityLook::gripping`), only to draw that.
- **Where:** natural caves and rock caves from the third level down; and by water in tropical and temperate rainforest, seasonal and boreal forest (`Place::RemoteWater`), as rare as drakes. The climate has no wetlands, so these are the nearest wet ground there is. Always alone: wyrms leave their young as they hatch, as snakes do.
- **It hunts** deer, elk, antelope, boar, goats, sheep, cattle, water buffalo and horses, at any hour, and gives up a chase as a drake does. Its call is a hiss.
- **Its body** gives wyrm meat, a hide and 10 kg of dragon scales, by its weight as for the others.
- **A wingless dragon now sleeps curled round,** its trunk bent the way its neck and tail go.
- **Odds** in the arena, 30 bouts each, nobody in armour: a group of four with 40% skill wins all 30, in about 25 seconds, hurt 13% on average (wyvern 39%, dragon 48%). A lone swordsman with 40% skill wins none. With 100% they win 1 and lose 1, and the other 28 run out of time at 90 seconds with neither dead, their Health down 84%.
- **The arena's figures for Huge and Giant creatures were wrong until now:** its swordsmen struck only from the next cell, which is mostly too close to stand to one that big, so they hardly ever swung. Those here were taken with that put right on a copy; the arena itself still has the fault. Taken again the same way, the group beats a dragon 29 times in 30, and a lone master beats a wyvern 18 times and a dragon once. The dragon's own entries above keep the old figures.

## 2026-12-26: The gates' new shapes (Claude's choices, for the owner to check)

- **The frame is 1.38 cells wide,** 1.44 at the plinths, where it was 1.14: the runes need a band that wide to stay readable round a curve. The openings are as they were, but start a tenth of a cell higher.
- **On a pointed arch** the gap between a code's two parts is at the point, as a rune bent over it could not be read.
- **Stone that burns black:** gates have much less of the pale ash the Astrolabe has.
- **A click on a jamb** counts as the gate, though it stands over the edge of the next cell.
- **Gates more than 14 cells from the player** in the Hall are drawn without their finest mouldings.

## 2026-12-26: The inn's lower floor (Claude's choices, for the owner to check)

The layout and the rule of a copy for each group are the owner's, in [The Way Inn](design/way-inn.md). Left open and settled so:

- **The circle's room** has an open way in 3 cells wide, with no door, and no light of its own until the circle lights it.
- **Every room there is open to look round:** doors are shut, none locked.
- **The common room's fire** is always lit, as the inn's others are.
- **A group formed below** comes together on the copy with the most of them, each where they stand.
- **Removed while logged out,** someone comes back where they were on that floor, on a copy of their own.
- **It counts as a basement,** so the maps' floor buttons show it as "B".

## 2026-12-26: Broken gates in the title picture (owner)

Broken gates are burnt on every face in the picture of the Hall (title screen, banner, link previews), as they are in the game. The nearest has a faint light on its front, so that it stands out from the sky.

## 2026-12-26: Which casters save Mana for their heal

That it goes by how clever a mob is is the owner's, in [mobs](design/mobs.md). Settled so, as first guesses:

- **Its Intellect decides,** not the brains' hidden cunning, which is as low for every ordinary mob whatever its kind. None save at 70 or less, all at 130 or more, evenly between: about a fifth of giants, over half of centaurs and three quarters of the rest.
- **Each mob is always the same sort,** rolled from its id, unless a spell or potion changes its Intellect.
- **A heal dearer than its full Mana** is never saved for, nor are Mana potions drunk towards it. About 1 caster in 100 knew only such a heal, and never cast anything.

## 2026-12-26: The icon is a gate half whole, half burnt (owner)

- **Whole on the left, burnt on the right,** cut out with a thin dark line: no box and no rounded corners, except where phones and Discord need a full square.
- **Solid gold up to 24 pixels.** From 32 to 64 the gate's real runes are drawn very bold; larger sizes show the render.
- **The planet fades out to the right in a straight fade.** A curved one was tried and dropped.
- **A real artist may revisit it** one day.

The sizes between (30, 40, 60, 72 and 96, for Windows' scalings) are drawn the same way, which is not the owner's: at 72 and 96 the render was too dark and soft.
