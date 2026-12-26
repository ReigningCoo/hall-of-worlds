# The Way Inn

The starting inn and hub off the Hall of Worlds: how it is found, how it is laid out, who sees whom there, players' own rooms, its folk, and Garrick Tailor's tutorial quests.

See also: [worlds](worlds.md) (the Hall and its gates), [places](places.md) (levels, doors, furniture), [quests](quests.md), [social](social.md) (companions and groups), [crafting](crafting.md) (benches and making furniture).

## What it is

The legend is that the inn has always been there, between the worlds. Its magic stops all fighting, but nobody has to give up their weapons. New characters start in it, everyone can come back to it from any planet, and a player's own room there is the same room whichever planet they came from.

It is one fixed place written in code, as the Hall is, with no generator and no seed. A test holds a fingerprint of it, so it only changes on purpose. In every other way it is a site like any other, with levels, stairs, doors and furniture. No mobs, plants, traps or cellar casks are rolled for it. It has a castle's stone look with plank floors, and no windows to the outside, because there is no outside to see.

## Getting in and out

- **In:** step off either edge of the Hall's walkway halfway between two gates on that side. Because the two sides' gates are staggered, that is always directly opposite a gate. Clicking or tapping there works too. The tile beyond stays void, and stepping off the walkway anywhere else is refused.
- **How it shows:** faint glints like mica on the marble, which is slightly worn there, and the same glints on the two cells inside the inn's entrance. They are drawn by a shader alone and nothing about them moves in the game. Reduce Motion keeps only the shimmer that comes from the viewing angle. There is never a large marker (owner): the way in is meant to be noticed or heard about.
- **Out:** any move onto the entrance door leads onto the walkway, directly across from the gate the character's Astrolabe is set to (owner). The key for leaving a site does nothing here.
- **A new character's first gate** is any along the Hall that isn't dark to them, rolled from their id, so new players are spread over the planets.

## The Astrolabe

- A wedge of the gates' own marble, wider than deep and leaning inwards on every side, in the foyer across from the table (owner). It shows the gate one comes out opposite: its address in runes as on the gates, golden handprints either side, and its planet turning in a crystal above.
- **Everyone sees their own**, whoever stands beside them, and nobody is sent anyone else's.
- **A rune not yet known** is only cut in the stone, hollow, where a known one is inlaid with gold: told apart by shape, not colour alone.
- **The crystal** glows golden for a gate that works, is smeared and cracked for one that is broken to the viewer (less and less as it recovers), and is black with no gate (owner). A character past the dark gates sees a clear planet in a cracked crystal. Seeing a broken one begins "The Broken Gates".
- **What it is set to is one gate, saved with the character, and the last thing to happen decides it:** going through a gate sets it to that gate, choosing on it to the one chosen, and dying to the nearest that isn't dark (see "Waking after dying"). So dying wins over the gate gone through before it, and what the Astrolabe shows is always where one comes out.
- **A gate that has gone dark since** still lets them out opposite it: nobody is ever shut in, and the crystal warns them.
- **Choosing on it** (owner): its panel, of the same marble, opens on a click or tap when one is at it.
  - The crystal changes to another planet the character has visited, to that planet's first gate, whose runes are its name.
  - The hands go round all 8 gates of the planet shown, including ones never visited.
  - A rune they know glows and can be changed for another they know, so any change takes two. While it is being changed it glows red in a frame. The runes they don't know are never offered.
- **An address that is no gate's** turns the crystal black and keeps them in the inn while it stands (owner). Leaving the Astrolabe puts back the last gate, however they leave it: closing the panel, walking off, logging out or dying. Trying the door does too, so it stops them only once.
- **An address longer than any gate's** (owner: eight different runes, the same for everyone on a server, for a character who knows all eight). Once a character knows eight runes, whichever they are, the panel offers eight empty places to fill and dial. If it is the one, something plainly answers: gold light in the black crystal, and words. It leads nowhere yet, so they leave the inn as ever.
- **The server alone knows it.** A try is answered yes or no, never how near it was, and it is never shown or logged. A character has 5 tries, then one more each 10 minutes, kept between sessions, so it can't be searched for (first guess). It is to go, once the circle below the inn is built in its place: see the [endgame](../endgame.md).
- It stops steps, like no other furniture, and leaves room for the largest folk to pass.

## The layout

All three floors are 41 × 50 cells.

**Downstairs:**

- A 3 × 3 foyer with an archway into the main room. It is kept free of anything to take, and holds the Astrolabe.
- The main room: seven small private rooms with doors along the left, seven booths along the right, the stairs in the middle, two fireplaces with armchairs at the front and one at the back, and up to 30 groups of tables and chairs scattered from a fixed seed. A clear cell is kept between groups, and tests check that everywhere can be reached.
- The bar runs across the back, open for three cells at each end so anyone may walk behind it (owner), with no flap. Behind it are racks of casks, bottles and spirits.
- The kitchen is behind the bar through a wide arch with no door. Stairs go down from its back left corner to the lower floor, always open.
- A brewing room and an ageing room are on the right.
- The treasury is a locked 5 × 5 room in the middle of the kitchen, seen through windows. Its 500 gold is to look at only.

**Upstairs** the corridors form an H, two cells wide, with bedrooms of four kinds round it:

| Tier | Room | Size | How many | Beds |
| --- | --- | --- | --- | --- |
| 1 | Simple Room | 3 × 3 | 20 | 2 |
| 2 | Comfortable Room | 4 × 4 | 14 | 3 |
| 3 | Fine Room | 5 × 7 | 4 | 4 |
| 4 | Luxury Suite | 9 × 7 | 2 | 5 |

The four rooms nearest the stairs on the west side, one of each tier, are the ones that become players' own. All the other bedrooms are locked and no key exists. Two spare rooms in the middle are locked and empty, with no use decided.

Chests in the foyer, the treasury and the locked bedrooms are to look at only: they can't be opened.

**The lower floor** (owner) is the staff's quarters, though none of them are ever seen there, round a room for a circle of runes:

- From the north: a common room with a fire, a hall across the floor, then two bunk rooms, two stores, a wash room and a linen room off the hall.
- The circle's room is round (owner), 21 across, in the middle, with walls at least 3 thick, 2 cells to walk round where the runes will be, and one open way in, from the north. It is empty and unlit until the circle is built. A corridor two wide runs all the way round it.
- Eleven private rooms open off the corridor: three cooks' and an empty made-up one on the west, four waiters' on the east, and Garrick's between two barkeeps' on the south. The cleaners sleep in the bunks. Garrick's bed has never been slept in, and the empty room waits for his successor.
- Doors are shut but none is locked.

## Instances

- At most 30 players share an instance. Someone coming in joins a group mate's instance if it has room, else the fullest one with room, else a new one. The fullest is chosen so the inn feels busy.
- Instances are kept by the server's home world and never saved. An empty one closes.
- A player in the inn stays saved with the world they came from and keeps that world's clock, so nothing about their planet is lost or skipped. This is why the inn is a site kept beside worlds and not a planet of its own.

**The lower floor has a copy for each group** (owner), and one for each player in no group; only members of one group ever share one.

- Someone down there keeps their place in the instance above, which stays open for them, and goes back up into it.
- Leaving a group, or being removed from it, puts them at the top of the stairs. Whoever is left stays.
- Joining a group while down there puts members together on one copy, where they stand; the last to leave a copy takes along what lay on its floor, so nothing is lost by it.
- What is left lying stays until the last person leaves, and then goes with the copy. It isn't cleared after two minutes as upstairs, since only the group can see it.

## Peace

Every blow is refused: attacks, shots, kicks, kicking doors, bashing and trampling. A spell works only on its caster: any spell that would reach out to somewhere else, friendly ones too, is refused, so nothing cast can touch anyone.

Things dropped in public rooms are destroyed after 120 real seconds, so the inn never fills with litter. The private rooms downstairs count as public. Things in a player's own room are kept.

## A player's own room

- Every character has one own room at a time (owner), starting with a Simple Room. A larger one is bought from Garrick or from either barkeep: 50 silver, 2 gold or 5 gold (first guess). There is no rent. A smaller one can't be bought back.
- On buying, the old room is given up and everything in it is gathered into the new one: bags on the floor keep their place from the door, and the rest goes into the new chests and wardrobe. It is refused while the character is standing in the old room, and while companions kept there would have no bed or basket in the new one.
- The room is saved with the character and is the same from every world.
- It is a copy of what that player keeps, laid over the instance's shared upstairs floor, and not a level of its own. A level of its own would mean moving between sites at the door. So two players can stand in "the same" room, each in their own: they are never shown to each other, nor each other's things.
- Its door opens for the owner alone, and locks itself again whoever shuts it. Nobody steps into an own room they don't have, even through a door someone else left open.
- The Simple Room has a small chest and no wardrobe. Larger rooms have more storage.
- Furniture a player has made or bought can be put down with Place, in their own room and only while standing in it. It never blocks the door, and only its owner can take it back. The room's own pieces can never be taken. Making furniture is in [crafting](crafting.md).
- Beds and Pet Baskets are where companions are kept: see [social](social.md).

## What the inn provides

- The kitchen, brewing room and bar are there to be used. Every tool is Common, and hearths and fires are always lit.
- Racks are full of sealed drinks and are refilled every minute. A player may fill their own vessel at the bar for nothing, to drink there.
- The barkeeps sell a tankard of ale, a cup of cider and a cup of wine, at a stranger's prices. What is paid for the vessel is a deposit (owner): a barkeep or a waiter buys it back empty for exactly that, never haggled over. They buy nothing else, and waiters sell nothing. Only vessels bought there have a deposit; it is less by as much as the price was haggled down. Whoever is talked to or traded with stands still for it.

## The inn's own things

- **Anything not bought is the inn's and goes when its holder leaves** (owner), and so do the effects of its food and drink. If money changed hands, or they cooked it themselves with their own ingredients, it stays.
- **What is the inn's:** what its racks and benches are stocked with, and whatever has any of that in it: a dish, a potion, a drink mixed. Using its hearths and tools doesn't make a thing the inn's.
- **What is the player's:** what they bought, Garrick's rewards, what the cook hands over and what the room's chest holds for the tutorial.
- A container and its drink are told apart: the inn's drink is poured out of a player's own tankard, which stays theirs. A player's own drink in one of the inn's casks goes with the cask.
- It is taken from all they carry and wear, their own room, their receive box and their companions' packs. The inn's things can't be sold, traded or handed to a companion.
- Effects of their own food and drink stay, and so does the alcohol from their own drinks, as if they had drunk nothing else.
- Leaving is stepping out into the Hall by any way. Logging out, and waking in the inn after dying, are not.

## The inn's folk

They are ordinary mobs with a part to play in the inn. They stand outside fighting, hunting and the usual choosing of what to do, and are never saved: each instance makes its own. Drawing them as anything lighter was not worth a second kind of creature.

**Patrons** are of every playable people, in plain clothes, with seven for every ten seats.

- They sit at tables, in booths and by the fires. A seat a player is on counts as taken.
- At each table someone speaks every 3 to 8 seconds and the others turn to them.
- Every 30 to 60 seconds one moves to another seat, and every 60 to 120 seconds one comes or goes by the entrance. A quarter of those leaving go upstairs instead for 3 to 6 minutes and vanish there, out of the way.
- They are Neutral, so shown blue. Staff and Garrick are Friendly, shown green.

**Staff** wear fixed uniforms and are named with their work, as in "Mara Tull, cook". There are three cooks, two barkeeps, four waiters and two cleaners. Peoples without hands are never staff.

- Waiters take orders from patrons and bring them. The orders and all the food and drink are pretend: no items exist.
- Patrons sometimes leave a mess (one time in two, at most 40 marks at once). Messes are marks on the floor or a table sent to players as a whole list per floor, and not items, so nobody can pick them up.
- Cleaners clear them. They go upstairs too, and vanish there only while no player is on that floor to see it.
- Inn folk shut doors behind them, which other mobs don't.

**Walking among them:** a route found by a click or tap goes round people where that costs no more than about three cells' walk each. Only the player's own journeys do this.

**Garrick Tailor**, the innkeeper, is a bearded human in plain clothes of Legendary quality. He wanders at half the staff's speed, stopping with his staff half the time and with patrons a quarter of the time.

## The welcome

A new character wakes in their own Simple Room. A Garrick only they can see comes to them there, and a note opens in his voice saying what the inn is and how to come back. He then walks out and vanishes. If the player leaves the floor first, he goes and the note is still shown. Seeing him alone is a general rule for mobs ("seen by one player"), also used for kept companions.

He walks on the shared floor, so others in the corridor see the door of that room swing.

## Garrick's tutorial quests

A fixed chain teaches the game a step at a time. It is always optional, and it is offered to characters who existed before it too.

| Quest | What it teaches | Reward |
| --- | --- | --- |
| Welcome to The Way Inn | What the inn is, by reading Garrick's note | None |
| A Room of Your Own | Taking a belt, keyring, pouch and two candles from the room's chest | What was in the chest |
| Something to Eat | Talking to the cook, reading a recipe scroll, cooking Egg Drop Soup and eating it | A Kitchen Knife |
| A Drink at the Bar | Talking to a barkeep, buying, drinking; Garrick tells of the deposit (owner) | A Waterskin, and the vessel bought |
| A Little Light | Casting a Light spell Garrick writes into the spellbook | A Mana potion |
| A Spell of Your Own | Designing a spell and casting it | A Mana potion |
| Out into the Hall | The Hall, going through a gate, and coming back in | A Herb Pouch |
| Into the Wild | Picking something that grows | A Mortar and Pestle |

- There is one book for the character, not one per planet, unlike every other quest list. The Quest Log shows it first on any planet, and it can be tracked like any quest.
- Steps count only while their quest is under way, and in order. Each quest is handed in beside any Garrick, in any instance.
- The cook hands over four eggs, five bottles of water and the scroll, once. Taking the quest again after giving it up, the character is only taught the recipe. The dish is Egg Drop Soup and not Boiled Egg, because a boiled egg needs 10 ml of water and water comes by the 100 ml bottle.
- Talking is done by clicking or tapping the person, within two cells. Their panel holds their quests and, for those who sell rooms, a Rooms tab. This is unlike towns, where the door stands for the person.
- **"The Broken Gates"** stands beside the chain, at any point of it: the first sight of a dark gate begins it (owner), once for each character, and asking him is all there is to do: the talk itself completes it. He talks of it first, then goes on with his own. What it is for is in the [endgame](../endgame.md).
- "!" and "?" stand over Garrick, and over the cook or a barkeep when a step needs them. The minimap shows them as dots, as they move about.
- The rewards are Claude's suggestions (first guess). A lantern is left out of the starting things: it is worth finding for oneself.

## Waking after dying

- **A character who dies wakes in their own bed** (owner), wherever and however they died, the inn and the Hall included. Others in the inn are implied to have carried them in. Ironman stays final: no bed, and none of Garrick's lines.
- It is the room they have now, whatever its tier, and its widest bed. Until they get up only their own client draws them in it, as nobody else sees into an own room; the server has them on the floor beside it.
- What Hard drops on the world map, in the Hall or in the inn itself is in the room's chests, or in a bag by its door if they are full. Elsewhere it lies where they fell.
- The Astrolabe is then set to the nearest gate of the planet they died on that isn't dark to them, one they have been through before if there is any. Dying in the Hall sets it to the gate across from the way in nearest to where they fell; dying in the inn leaves it as it was.
- **Garrick half remembers** (owner). On first arrival he could swear he knows them. After the first death he starts the same speech and catches himself; after the second he is sure he has said it; after the third he says they know it all already, and next time to just come downstairs. From then on he leaves them be. He explains nothing of the loop.
- Each line is said once: the count, and whether he still owes a line, are saved with the character. If they go downstairs before he reaches them, he lets it go.
- Players can't otherwise lie in a bed.

## Decided, not built

- **The circle of runes** (owner) in the lower floor's empty room: all 32 runes in two rings, burnt and cracked until the character has won. A rune is lit while someone there knows it, or someone who has gone through does, and with all of them lit a portal opens to the endgame's final area; until that exists, nobody can go in. It replaces the longer address dialled on the Astrolabe. The rules are in the [endgame](../endgame.md).
- **Garrick's words about broken gates** (owner): rumours, and no longer a plain promise of a rune, with more to ask him after the first one. See the [endgame](../endgame.md).
- **No rune magic in the inn** (owner) but the circle, own rooms included, once players can write runes ([magic](magic.md)). A runed thing carried in sleeps there.
- **A successor to Garrick**, seen only by characters who have finished the main story: see the [endgame](../endgame.md).
- **Real food and drink** served to patrons, once cooking by mobs exists.
- **Varied floors**, such as flagstones in the kitchen and inlay in the suites. This needs a floor kept per cell and not per level.
- **Reading the welcome again**, perhaps from a notice board. The owner hasn't settled how.
- **A use for the spare and the locked rooms.** What they are for isn't decided.
- **Staff working upstairs**, and other mobs shutting doors as the inn's folk do.
- **Tutorial gaps to close:** measuring small amounts of liquid, Garrick walking out of reach while his panel is open, a full pack when a reward is due, and a finished Garrick quest showing a "!" in the log.
- **Memory:** the client uses far more memory after entering the inn than elsewhere, enough to stop on a small tablet. A fix is agreed as its own piece of work.

## Where to look

- Layout, rooms, seats, posts, room sales: [shared inn](../shared/inn.md)
- The Hall and the ways in: [shared hall](../shared/hall.md), [inn glints](../client/inn_glints.md)
- Tutorial: [shared tutorial](../shared/tutorial.md), [client tutorial note](../client/tutorial.md), [talk panels](../client/talk.md), [quest log](../client/quest_log.md)
- Instances, folk, own rooms on the server: [server](../server/server.md)
- Putting furniture down: [place furniture](../client/place_furniture.md)
- The story it belongs to: [endgame](../endgame.md)
- Players' page: [The Way Inn](../../the-way-inn.md)
