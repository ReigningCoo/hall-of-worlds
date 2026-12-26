# Worlds

What a planet is and how it is made: seeds, time and sky, land, climate, rivers, roads, weather and fog, the World Gates on it, and the Hall of Worlds that joins every planet. What stands on the land (pois, sites, the wilderness) is in [places](places.md).

See also: [places](places.md), [the Way Inn](way-inn.md), [movement and senses](movement-senses.md), [foundations](foundations.md), [server](server.md), [looks and sound](looks-sound.md).

## Seeds and generators

- A world has one secret seed, kept by the server. From it come, one way only, a public terrain seed (sent to clients, who make the land themselves), a secret pois seed, which the world's own random secret goes into too (owner; [foundations](foundations.md)), and a public world id. Anything that would give away a hidden place (pois, roads, map seeds) is worked out by the server and sent, never made by the client. Suns, moons, climate, rivers and World Gates come from the public seed, so they need no messages.
- One world map point is about 1 km. A planet's radius is 1,500 to 6,500 km. The map wraps east to west but not north to south.
- Three generators make the land, with the odds set by the owner: Continents 70%, Plates 29% (continents shaped by how drifting plates meet: ranges, trenches, island arcs, rifts), and Desert 1% (dry, warm worlds with water only in the deepest hollows). Continents and Plates put 20% to 45% of the planet above water.
- The land's noise is sampled on a cylinder, not a sphere, because it is simpler and cheaper, above all in a browser. The price is that the map pinches near the poles, so everything past 80° latitude is ice where nobody may step and no poi stands (owner).
- The world map has a version of its own. Raise it only for changes that matter. Saved worlds carry on when it goes up. A new kind of place is rolled from its own hash and takes over from what its chunk rolled, so nothing else on the planet moves.

## Time

- One real second is one game minute, so a game day is 24 real minutes. The clock runs whether or not anyone is playing, is saved, and stops only with the server or a pause.
- The whole planet has one time of day (owner). Not time zones: simplicity matters more.

## Suns and moons

- A planet has 1 to 3 suns (two in 5% of worlds, three in 0.1%) and 0 to 5 moons (one is most common), each with a colour and a name.
- The main sun's day is exactly 24 hours, with 12 to 16 hours of daylight and noon at 12:00. Moons take 7 to 90 hours to go round and show real phases. There are no eclipses.
- They give light and are not drawn in the sky. Whatever needs the sky asks the same source: outside light, tides, dawn mist, quests that want a moon up ([quests](quests.md)) and traps that sleep by day ([places](places.md)).
- Outside light follows the sky once a game hour, and spills into sites through openings and down stairs open to the sky. The server says which stairs those are. A cell takes the strongest spill rather than adding them up. How it is drawn is in [looks and sound](looks-sound.md).

## Tides

- The water level is the moons' heights averaged by their mass, times the planet's tide reach. The reach is at most 10 m, for the most tilted planet (owner: realistic). A world with no moons stays at mid-tide.
- Averaged, not added up or taken from the highest moon, so the range is the same however many moons there are.
- The tide moves once a game hour, by the server's clock, and walking on the world map follows it (owner). Anyone caught in open water may step in any direction, so nobody is ever stuck.
- Pois and World Gates always stand above the highest tide. Roads are laid as if at high tide.
- The minimap and full map always show mid-tide water, so a map stays consistent and its colours never need working out again (owner). The 3D world map shows the real tide.
- The wilderness stays at the lowest tide for now (see "Decided, not built").

## Climate and biomes

- Temperature and moisture at a place pick one of nine Whittaker biomes: Tundra, Boreal forest, Grassland, Woodland, Seasonal forest, Temperate rainforest, Desert, Savanna and Tropical rainforest. The biome decides ground, plants, animals, some kinds of poi and how slow walking is.
- Climate comes from the planet: its tilt (15° to 35°), its suns' heat, its own warmth, and belts of rain (wet at the equator, dry near 30°, wet near 60°, dry at the poles). Air cools by 6.5 °C a kilometre of height.
- The sea freezes below about −6 °C and land is under snow below about −8 °C. Frozen sea can be walked on. Climate is the only source of lasting snow and ice: there is no separate snow line to set.
- The climate has no wetlands, so there are no marshes yet.
- Tree cover and low growth come from climate and patchy noise. On the world map they are only paint; in the wilderness they decide where trees and grass really stand.

## Rivers

- A chunk may have a river's source: 3% of chunks in desert up to 30% in rainforest. A river runs downhill for at most 256 points and stops at the sea or in a low point.
- Rivers never block. On the world map, a step onto one off a road is a wade and practises Swimming. A road crosses by a bridge.

## Walking the world map

- The world map is walked at 15 points a second on open ground, a quarter of the usual speed (owner), so that World Gates are minutes apart. Not a smaller world scale instead: that was planned and given up.
- Off the roads each kind of land slows a step: grassland 1.2 times, forest 1.3, jungle 1.5, snow 1.8, desert 2. Pioneering takes some of it off ([characters](characters.md)).
- Slopes cost time on the land's broad shape only (its three largest layers of noise), because small bumps cost the same on any route. The aim (owner): a route goes round a mountain about 4 chunks across and over a much larger one.
- Open water blocks unless the character swims well enough ([movement and senses](movement-senses.md)). Routes are looked for within 320 points of the player. A click that can't be reached walks to the nearest point that can.

## Roads

- Towns within 6 chunks of each other are joined by a road, unless a third town is nearer to both. The road's kind goes by the smaller town: Hamlets a Path, Villages a Track, Towns a Road, Cities a Highway (owner).
- Walking along them is 1.25, 1.5, 1.75 and 2 times as fast as open ground. Only steps along the road count, not steps across it.
- Larger roads mind slopes less when they are laid (a Highway counts 85% of a slope, a Path all of it), so they run straighter. 80% made them too straight (owner).
- Roads never run on water or ice. They are not merged: where two overlap, the larger is drawn on top.
- Pyramids, towers, castles and forts each get a spur to the nearest town in range: a pyramid a Path, a tower a Track, a castle or fort a Road, or the town's own kind if that is smaller. The spur is sent to everyone near even while the poi is hidden: a road that seems to lead nowhere is the clue (owner). Spurs never join the towns' network, so towns and their own roads don't change.
- The server works out a world's roads once and saves them only as a shortcut, with a version of their own.

## Weather

- Cloud and rain come from noise over place and time, drifting east, so everybody at a place sees the same weather and it can be worked out for any moment.
- What falls goes by temperature: snow when cold, sleet when a little warmer, else rain, with hail in the heaviest. It falls only below the cloud base (owner). One shared rule answers "does anything fall here", for drawing, lightning and catching Rain Water alike.
- Lightning is only a sight and a sound: it harms nobody. It comes in the heaviest rain where it is not cold, in up to 9 of 100 seconds. The server decides it, because only the server knows where nobody stands and no poi is near, and everyone in the same storm sees the same bolt.

## Cloud base, fog and lying snow

All the numbers in this section are first guesses, to be tuned by eye.

- **Cloud base:** each place has a height, in metres, where clouds begin: about 3,000 m in dry, warm, clear air, falling with damp, cold, cloud and rain to no lower than 150 m. On the world map the clouds lie at that height and peaks rise through them.
- **Hill fog:** ground near or above the cloud base is in the cloud. It starts 100 m below the base and is full 200 m above it, at a density of up to 140: about two cells of sight.
- **Dawn mist:** low ground (below 1,500 m) in moist, clear weather gets thin mist from some 3.6 game hours before sunrise until about 1.4 after, up to a density of 45: about six cells of sight.
- **Fog is a density per cell**, 0 to 255. Outdoor fog lies on outside cells only. Fog and steam made by spells lie on the cells they fill, and a cell has the thicker of the two. A line of sight adds up the fog it crosses and ends at 255, so thin fog shortens sight and steam (255) blocks it at once.
- **Light ignores fog** in the rules: a lamp lights the same cells, they just can't be seen from as far (owner). **Fog muffles all noise:** a full 255 of it about as much as a wall. Mobs see and hear by the same rules as players. The rules for sight and noise are in [movement and senses](movement-senses.md).
- The Fog spell (Water with Air) and steam (Fire with Water) are in [magic](magic.md). How fog is drawn is in [looks and sound](looks-sound.md).
- **Lying snow:** while snow is falling and it is cold enough, it lies on outside cells and halves the sound of footsteps. It is gone when the snow stops, and is never saved. Not a lasting cover, for now (owner).
- The server works out each level's weather about once a game minute and sends it. The client never works it out for a rule, because it uses floating point sums that could differ between machines.

## World Gates

- Every planet has 8 World Gates (owner), found from the public terrain seed. A character always knows where they are, and the woods on the map are cut back round them.
- Each stands within 60° of the equator, on land with room round it, and away from the others: 2,500 points or a sixth of the planet's width, whichever is smaller. If a planet can't meet that, the rules ease in rounds until all 8 are found.
- On an average planet the nearest other gate is about 4 minutes' walk. No other poi shares a gate's chunk.
- In the wilderness a gate stands as it does in the Hall, in a clearing on the land's own ground. Stepping onto it goes through. Coming back from the Hall always arrives at the gate on the world map (owner).
- Only players go through (owner). A mob treats a gate as blocked, and a player's companions wait in their room at [the Way Inn](way-inn.md). A route never crosses a gate it was not sent to, so walking past one never takes anyone through by surprise.
- A gate a character has gone through has orange water instead of blue, in the Hall and on the planet alike. Only going through counts, not seeing it. This belongs to the character for good and outlives a planet being remade.
- **One of a planet's 8 gates is dark** (owner), the same for everyone on a server. Nobody it is dark for can go through it from either side: in the Hall it is only a floor to stand on. Relit from its planet, it recovers for an hour, quickly at first and then slower, until a clear moment when it is whole (owner); it lets everyone through meanwhile, and 24 hours after that another goes dark. Which one comes from the server's own secret seed, so nobody can work it out.
- **Crossing back into the Hall through a recovering gate teaches a rune** (owner): the first in its code the character doesn't know, once for each relighting. Every other rune in that code gains 5 percentage points, up to 75%, known or not (owner), so a rune met often enough is learned that way too. Runes are knowledge, a magic signature, and not items (owner); each is a hidden skill ([characters](characters.md)).
- **Dark gates work for whoever has won** (owner), though they look as broken, unless anyone in their group hasn't, logged out or not. How they look is in [looks and sound](looks-sound.md).
- **A dark gate is guarded on its planet** (owner): by a void boss, mostly with a group ([mobs](mobs.md)).
- **Anyone beside a dark gate can relight it**, for everyone, in 10 seconds of standing still unhurt. Of several at it, the first to finish does it. It gives nothing yet but the chance of a rune (Claude).
- **Nobody is stranded:** only one gate of 8 is ever dark, a character always knows where all 8 are, and nobody new to a planet arrives at a dark one. Someone going into the wilderness at one, or at one relit but not yet restored, arrives 30 cells off, out of its guards' sight, and there is always a way in behind them.

## The Hall of Worlds

- The Hall is one marble walkway, 3 tiles wide and 2^33 tiles long, joining up with itself in a starry void. It has no generator and no seed: fixed rules say what stands where, so it is the same on every server.
- There is a gate every 4 tiles on each side, standing just beyond the edge. The south side is offset by 2, so gates stagger (owner): each gate faces a plain edge tile across the walkway, and those tiles are the hidden ways into [the Way Inn](way-inn.md).
- That makes 2^32 gates onto 2^29 planets, 8 each. A planet's seed is its number, and is public (owner).
- Neighbouring gates lead to unrelated planets: each eighth of the Hall holds one gate of every planet, shuffled its own way. The same rule runs backwards, so any gate on a planet finds its place in the Hall at once.
- Every gate carries a code of 7 runes from an alphabet of 32, written as three and four. It holds the gate's address and its design, and the design part catches most mistyped codes. Runes are drawn from their strokes, never with a font, so they look the same everywhere.
- There are 8 gate designs, in white marble with thin veins of mithril (owner). The Hall's colour goes once round the whole wheel along its length.
- Players are not meant to walk the Hall from end to end. Travel to a chosen gate is by [the Way Inn's Astrolabe](way-inn.md#the-astrolabe), the only place where a gate's code can be dialled, never at the gates themselves (owner).
- The Hall is drawn gently bending and twisting, but in every rule it is straight and flat ([looks and sound](looks-sound.md)).

## Decided, not built

- **What runes are for** (owner): a circle under [the Way Inn](way-inn.md) that opens the way to the end once all 32 are known there, in place of the 8-rune address beyond the Hall; and rune magic ([magic](magic.md)). The rules are in [the endgame](../endgame.md).
- **More ways to learn them** (owner): rune stones, quests, disarming magical traps, and writing, the only way past 75%.
- **Rune gates** (owner): two identical addresses of 6 to 8 runes marked on places themselves lock together as a pair, even between planets, as each World Gate's two ends already are. Anything that steps on one goes through, creatures too. Nothing in the game or the players' pages says so. The rules are in [the endgame](../endgame.md).
- **Tides in the wilderness:** water there should follow the clock as it does on the world map.
- **Lakes** where a river ends in a low point, instead of the river just stopping.
- **Each world its own hue** for living land, green the most likely. The colours can already be turned, but every world has a turn of 0.
- **Marshes:** wet ground with Mud and Murky Water, which exist but which no generator places. The climate needs a way to say where wetland is; altitude plus the biome is one idea (not settled).
- **Pois by climate:** choosing kinds of place by the belts of rain (an idea, not settled).
- **Fog and cloud numbers** are to be tuned in play.
- **The turning globe as the loading screen** between planets ([looks and sound](looks-sound.md)).

## Where to look

- Making the planet: [world](../shared/world.md), [surface](../shared/surface.md), [climate](../shared/climate.md), [river](../shared/river.md), [vegetation](../shared/vegetation.md), [road](../shared/road.md), [rng](../shared/rng.md).
- Sky and weather: [celestial](../shared/celestial.md), [weather](../shared/weather.md), [fog](../shared/fog.md).
- Walking: [movement](../shared/movement.md), [pathfinding](../shared/pathfinding.md).
- Gates and the Hall: [world_gate](../shared/world_gate.md), [hall](../shared/hall.md), [endgame](../endgame.md).
- Drawing: [world_map](../client/world_map.md), [surface_style](../client/surface_style.md), [hall_view](../client/hall_view.md), [planet_view](../client/planet_view.md), [minimap](../client/minimap.md), [lightning](../client/lightning.md).
- Players' pages: [gameplay](../../gameplay.md), [weather](../../weather.md).
