# Places

What stands on a planet: pois and how they are found, the wilderness between them, the sites inside them (buildings, caves, towns, farms, camps), and what fills those sites: doors, furniture, fires and traps. The land itself is in [worlds](worlds.md).

See also: [worlds](worlds.md), [the Way Inn](way-inn.md), [mobs](mobs.md), [movement and senses](movement-senses.md), [crafting](crafting.md), [food and gathering](food-gathering.md), [items](items.md) (shops), [quests](quests.md).

## Pois

- A poi (point of interest) is a place on the world map that can be gone into. The map is cut into chunks of 64 points. A chunk has at most one poi, and 80% try for one (owner), on dry land above the highest tide. The world's pois seed and the chunk's position alone decide the kind, the exact spot and the secret seed of what is inside.
- There are 42 kinds. 34 plain ones (huts, cottages, tents, towers, castles, forts, pyramids, ruins, crypts, caves and more) are equally likely. The rest take over from what a chunk rolled: Hamlets 3%, Villages 1.5%, Towns 0.5%, Cities 0.2%, farms 6% where crops grow, herbalists' huts 4% in forests, oases 10% in desert, and bandit camps 2.5% of the plain places 2 to 4 chunks from a town.
- Desert keeps only one poi in four, oases aside. There are none past the polar ice or in a World Gate's chunk.
- The client gets only an outside look of a poi (its size, floors, whether it is ruined), never its seed, so the model on the map matches the site without giving the inside away.

## Finding places

- Towns are known to everyone. Every other poi is hidden until the character finds it, and the server never sends one that isn't known (owner).
- A poi is found by a step ending within 8 points of it on the world map (about 11 while searching, which is twice the area), or in the wilderness by seeing its way in or standing in it. Knowledge belongs to the character.
- Woods on the map are cut back only round places this character knows, so a clearing never gives one away. Roads to the largest hidden places are deliberate clues ([worlds](worlds.md)).
- A server can choose to have every place known from the start, for a more relaxed game. It is off by default.
- A known poi can be entered from within 11 points on the world map.

## Names

- Towns, castles ("Castle ..."), forts ("Fort ...") and bandit camps ("Red Hand Camp") have names made from their seeds. A town's name suits its height above the sea, and about half have a word for their size.
- A character learns a name by going there. Until then the place is called by its kind. Names are not unique. A ruined place has "Ruined" in front.

## The wilderness

- Between pois lies the wilderness: 16 cells to a world map point, made on demand in blocks of 64 by 64 cells. It has no edges. Only what changes is saved, never the land.
- Trees stand on at most 35% of cells. A tree blocks walking but not sight. Water within 8 cells of land is shallow enough to wade. Rivers are up to 17 cells wide, and roads cross them on bridges.
- A poi's first level is set straight into the land as a cutout. It is one place, not two copies: what happens there in the wilderness has happened in the site. Going into a poi from the world map arrives in the wilderness at its entrance (owner). Other levels are reached from it by stairs.
- A cave with a side mouth is a hill of solid rock, 3 to 8 cells deep round its caves and with no hollows in its outline, so its shape gives less away (owner). A place entered by a hole shows only the hole, in a small clearing.
- Trees keep 8 cells away from a poi and thicken to normal by 24. Known pois have a hatched border 2 cells wide that leads back to the world map when clicked. Walking across it does nothing.
- Open ground in a cutout follows the land (owner), while anything covered stays flat, a building at a time, level with the ground at its doors. So a street climbs and its houses go up in steps.
- A world road's last stretch bends to the town's nearest way in, only inside the town's own chunk, so neighbouring chunks still agree on every cell.
- Any outside cell of a site's first level leads out to the world map (owner); a cave's only from its edge. A character who walks out of a site goes back in where they left it.
- A block of wilderness nobody has been near for an hour forgets its dead creatures and makes them anew (first guess). Who lives there is in [mobs](mobs.md).

## How sites are made

- A poi is the way into a site of one or more levels, always the same from its seed. Every cell that can be walked can be reached from a way in without finding a secret door or crossing water, except upper floors cut off by ruin.
- Furniture, windows, pens, casks, benches and traps are placed after the level is made, each from its own hashes, so a new kind of decoration moves nothing in a saved world. When a floorplan itself must change, saves of older sites are forgotten during development, rather than keeping old generators working.
- **Buildings** are split into rooms that fill their outline: a rectangle, cut or rounded corners, or a circle. Bigger ones have more floors, and more staircases between them. Half the time all floors are the same size, else they shrink as they rise. Towers have at least 5 floors, all the same size but perhaps for a smaller top, and castles and forts at least 3 (owner). Pyramids narrow by 3 or 4 cells a side each floor until no room fits. About 8% of inside doors are secret.
- **Windows** need wall on both sides. Castles, forts and towers have them only above the ground floor, pyramids none (owner). About 30% of the places where one fits have one.
- **Ruins:** 30% of buildings are ruined, 60% in desert, from level 1 to 5 (first guess); tents and ice shelters never are. The floorplan stays, then cells are lost: the ground floor to bare ground, floors above to holes. A hole lets sight and light through, can't be walked on, and one cell of it can be jumped.
- **Caves** are irregular chambers joined by winding passages, never rectangles, with rare skylights and pools of water or lava. Dug places such as crypts are made the same way, with doors.
- **Stilt huts** stand on covered ground: open to walk under, but with no weather and no sky light.

## Castles and forts

- A castle is a wall 40 to 70 by 36 to 60 cells round a courtyard and a keep. Square towers stand at its corners and gate, each with its own stairs. 60% have a moat.
- A fort always has a basement (owner), and half have a wall round them, of planks, stone or logs.
- A gate is two doors side by side that open together.

## Towns

- A Hamlet has 3 to 8 buildings, a Village 9 to 25, a Town 26 to 60, a City 61 to 150. They grow along a straight road, a T or a crossroads, with side roads and gardens, and better road surfaces in larger towns.
- Town buildings are solid: a door is used from outside, never walked through. Neighbours have a gap that can be seen through but not walked (owner).
- A town's main roads point towards the towns it is joined to. They go by which towns those are, not by the routed roads, so a change to road laying never changes a town.
- Walls are rarer the bigger the town: 60% of Hamlets, 45% of Villages, 30% of Towns, 15% of Cities. There is a gate at each road's end.
- Buildings are mostly houses, then shops and crafts by weight, each copy halving that kind's chance (owner). Every town tries to have a miller, with a 5 by 5 windmill (owner). A Potter comes from 9 buildings and a Glassworks from 26.
- A shop has a hidden keeper: a person who is never on the map, whose pack is the shop's stock and whose memory is the shop's (owner). What shops sell and pay is in [items](items.md), the workshops at town doors in [crafting](crafting.md), and quest givers in [quests](quests.md).

## Farms, huts, oases and bandit camps

- **Farms:** a two-floor house, 1 to 8 fields behind low fences that can be jumped (owner) or entered by a gate, a pond in a third of them, and pens: a poultry yard at 85%, a sty at 60%. 35% of crop fields are orchards. Kept animals never pass a gate or a fence. What grows is in [food and gathering](food-gathering.md).
- **Herbalists' huts:** a small house, always with a basement, and 3 to 5 beds of herbs.
- **Oases:** one or two pools ringed by grass and trees, in open desert.
- **Bandit camps:** 3 to 6 tents round a fire that the bandits keep alight, with crates and sacks. While the camp stands its band also lies in wait on the roads round it, so the danger is felt before the camp is found (owner). A camp cleared for a bounty stays cleared.

## Doors

- A door is closed, open to a side, or broken, and has a quality, a material and a style. Today all are Common wood. Most start shut (70% inside, 90% outside); in ruins 30% are broken.
- A door opens away from whoever opens it, a secret door towards them. Nobody is pushed out of a doorway.
- 10% of doors are locked and 2% of secret ones, never a gate. The key is always carried by someone on the level who can be reached without it. A locked door can also be kicked in: it takes 20 harm to break one, metal three times that.
- A door is saved only once it changes, and each character remembers doors as they last saw them.

## Furniture

- Furniture never cuts anything off. Stepping over a table costs 3 times a normal step, a seat 1.5 times. How many pieces there are, and where, are first guesses.
- **Furniture with places** is one idea used throughout: a piece that holds certain things in set places. Crafting benches hold tools, racks hold casks or bottles, bars hold drinking vessels, fireplaces hold kindling, chests hold anything. All are kept, shown and shared by the same rules.
- **Cask racks** are made for one size of cask and stand against a wall, stacked in a pyramid. The larger casks lie in cradles, the largest on a stand of its own. **Wine racks** hold 20, 44 or 68 bottles, **spirit racks** 9, 18 or 27 on a table or counter. Sealed drink ages 10% faster on a rack.
- **Bars** join into runs, with a flap to get behind. At a bar a vessel can be filled from any drink stored in the same room, but never from a cask on the ground, and a cask needs a tap.
- **Chests** hold 6 by 4 or 8 by 5 cells of anything. **Wardrobes** hold 4 by 8 or 8 by 8, only of clothes and armour. **Beds** can't be slept in, and whether they ever should be is not settled; at The Way Inn they keep hirelings ([way-inn](way-inn.md)).
- **Games tables** are set out for chess or Hnefatafl. The games are kept apart from the furniture so they can be made playable.
- **Decor** hangs on walls: trophies, shields, tapestries, herbs, signs, sconces. Only chandeliers hang from a ceiling, because anything else there confuses the player and the camera (owner). Sconces, chandeliers and candles are always lit, and light the place, never a player.
- Castles and towers are furnished with bedrooms, a great hall with a fireplace, and decor by room. Those that people live in are lit. Ruins have lost some of it, more the worse the ruin.
- **Cellars:** 80% of castles, 50% of stone towers and 40% of wooden ones have a room of 3 to 8 large casks: some empty, some vinegar, most a drink aged up to 120 game days (first guess).
- Players can put furniture down only in their own rooms at [the Way Inn](way-inn.md).

## Fires

- A campfire is made with kindling on open ground and burns it a piece at a time, 5 to 10 real minutes each by the wood, with at most 5 pieces waiting. Each piece leaves Ash.
- A fire can be put out by hand (owner), so it stops using its fuel, light and sound. The burning piece is lost and the rest come back as kindling. Hearths and fires that are always lit can't be put out, nor can a bandit camp's until the camp is cleared.
- Campfires hurt nobody and don't spread. A burning oil or pitch trap does both.
- **Standing on a lit hearth, forge, furnace, kiln or fireplace burns** (owner), players and mobs alike: 1 Health on stepping there and each second after, as a flaming trap (first guess). A bench burns over all its cells, a fireplace only where its fire is. They can still be walked over, but found routes go round lit ones, and nobody wakes at the inn on one. The inn's folk and those floating or flying aren't burned. Campfires don't burn yet.
- A fireplace is lit and fed from its own log basket. It cooks as a poor hearth: no oven, no tools of its own and no bonus. Cooking and hearths are in [food and gathering](food-gathering.md).

## Traps

Unless marked (owner), every number here is a first guess, for the owner to check in play.

- **What there is:** Snare, Jaw Trap, Pit, Spiked Pit, Spike Trap, Caltrops, Arrow Trap, Oil and Pitch Traps, Net, Deadfall, Trapdoor, Gas, Alarm and a poisoned Needle in a lock or lid. Each has its own trigger built in: weight on a cell, a line across it, a door or lid opened, or fire (owner).
- **Links:** a Tripwire or Pressure Plate can set off traps elsewhere, and traps link into sequences: each link at most 5 cells, at most 4 traps after any one and 8 in all, half a second a step.
- **Setting one off** goes by weight, so a rat may cross what a person can't. Someone floating passes what is stepped on, but not a line. Knowing of a snare or an alarm is enough to step past it; knowing of the others is not.
- **What they do** follows each trap's nature: harm by quality through the armour at that place, bleeding, slowing, poison, a hold that has to be broken, a fall to the floor below, or a bell that brings the level's people. The chance to bleed starts at 50% (owner), less for dodging, and Toughness lowers the bleeding.
- **Safeties** let those who live there pass: a lever or a hidden hole that holds a trap off for 30 seconds, a catch held by heat, a lock with a key, or one that sleeps by the sky, such as by day.
- **Where:** caves, ruins, crypts, castles, forts, towers, pyramids and quests' dungeons most, on the ground, doors and chests. Never in towns, farms, herbalists' huts, oases or the inn. Kobolds are the great trap makers (owner): each one on a level adds a trap. At most 10 a level.
- **Denizens** know their own traps. They step past snares and alarms, work levers, holes and locks, go round the rest and answer an alarm. Strangers, other mobs included, set them off. A companion knows the traps its owner knows, its owner's own among them, and leaves a door shut whose trap they know of until the trap has been dealt with or the door is open (owner).
- **Coming onto one** by a teleport, or by being knocked there, sets it off as walking does, for players and mobs alike (owner).
- **Finding:** what a character knows is theirs, shared with their group. Searching shows only that a trap is there. Detect Traps finds them twice as well and tells the kind and the safety. The magic effect Identify finds them too.
- **Disarming** takes 3 to 15 seconds, at 30% plus 0.6 for each percent of skill, kept between 5% and 95%, and harder when poisoned. The worse half of failures set the trap off. A disarmed trap is left on the ground if it is a kind that can be carried, with any arrows it still had.
- **Puzzles:** a built or dug site of more than one floor may have a trap held off by 2 or 3 parts, each to be put on or off, often on different floors. They can always be solved, and no part lies behind its own trap. Never in natural caves or quests' dungeons.

### Players' own traps

- A character can have 10 traps set on a planet at once, each lasting 2 real days. In the wilderness only snares and jaw traps can be set. None can be set in towns or the inn.
- A player's trap catches only mobs and animals, never another player (owner).
- Setting an Arrow Trap takes up to 12 arrows the player carries, and it can't be set with none. The player is told how many it took, or that they have none (owner). It shoots those very arrows, and disarming gives back what is left of them.
- Snares and jaw traps in the wilderness catch small game by world time, even with nobody near: a snare up to 12 kg, a jaw trap up to 30 kg. The odds each game hour go by Trapping and the trap's quality, at most 25%. The catch stays as long as its trap, alive for the first real day and then dead and spoiling by the usual clock (owner). Butchering a live one kills it.
- Smithing, Woodwork and Leatherwork make traps ([crafting](crafting.md)). Nets, gas and alarms can only be found.

## Saved Areas

- A Saved Area is a fixed, hand-editable copy of a site or a square of wilderness, kept as a file with the project, for building and testing places. It is loaded but never written back by play, and only a single-player host can open one. Keeping players' lasting changes the same way is possible later, but not planned.

## Decided, not built

- **Castle wall walks** joining the towers.
- **Other floors seen better:** pitched roofs, dark rooms behind set-back walls, and windows that aren't black.
- **Digging, building and mining** by players, and with digging, setting pits of their own (owner). Cave rock is already sorted by kind of stone, so mining can ask what a wall is.
- **Lock picking**, and doors of other qualities, materials and styles.
- **Magical traps**, a different sort from built ones: written in runes, by the rules of rune magic, and so are rune locks on doors and chests. Disarming a trap has a 50% chance for each rune in it of giving some practice (owner). Working old sentences stand in towers, ruins and tombs, for players to learn by reading. See the [endgame](../endgame.md).
- **Rune stones** (owner): ancient standing stones in deep places and hidden in the wilderness, one rune each. Studying one gives 25 points of that rune, never past 50%, once for each character and stone, so two stones teach it. Its rune works round it, as a hint. Taking or carving one destroys it, and it comes back in time. How common they are is a first guess for when they are built.
- **Clues to trap puzzles:** each part already keeps what it should be, and a seed for its clue.
- **More from traps:** mobs falling through trapdoors, mobs with trap skills of their own, creatures outside minding traps at a site's edge, burning shots lighting oil in the wilderness, gas that lingers, finds shared with group members who are offline, an alarm shown on screen, and traps wearing with use, to be looked at once traps have been played with (owner).
- **Marshes and murky pools:** Mud (slow to wade) and Murky Water (deep, its bed hidden) work in every rule, but no generator places them.
- **Magical fuel** that burns without being used up.
- **Playable chess and Hnefatafl**, if the owner wants games within the game.
- **Milling as paid trade** at a town's mill ([food and gathering](food-gathering.md)).

## Where to look

- Pois and land: [poi](../shared/poi.md), [place_name](../shared/place_name.md), [wilderness](../shared/wilderness.md), [relief](../shared/relief.md), [search](../shared/search.md).
- Sites: [site](../shared/site.md), [dungeon](../shared/dungeon.md), [door](../shared/door.md), [shop](../shared/shop.md), [saved_area](../shared/saved_area.md), [floor_sight](../shared/floor_sight.md).
- Furnishing: [furniture](../shared/furniture.md), [furnishings](../shared/furnishings.md), [cask_rack](../shared/cask_rack.md), [bottle_rack](../shared/bottle_rack.md), [bar](../shared/bar.md), [chest](../shared/chest.md), [cellar](../shared/cellar.md), [decor](../shared/decor.md), [board_game](../shared/board_game.md), [crafting_bench](../shared/crafting_bench.md).
- Fires: [campfire](../shared/campfire.md), [fireplace](../shared/fireplace.md).
- Traps: [trap](../shared/trap.md), [traps on the client](../client/traps.md).
- Server and drawing: [server](../server/server.md), [site](../client/site.md), [dungeon_map](../client/dungeon_map.md).
- Players' pages: [gameplay](../../gameplay.md), [traps](../../traps.md), [bandits](../../bandits.md), [casks](../../casks.md).
