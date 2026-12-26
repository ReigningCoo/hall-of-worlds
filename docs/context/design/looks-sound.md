# Looks and sound

How the game is drawn and what it sounds like: the style, both maps, terrain, liquids, textures, plants, light, shadows, fog as drawn, creatures' models and animation, item pictures, music and sound effects. None of it is a game rule. Rules about sight, light and noise are in [movement and senses](movement-senses.md).

See also: [worlds](worlds.md) for terrain, climate and weather, [places](places.md) for what sites hold, [the interface](interface.md) for panels and icons, [creature models](../creature-models.md) for birds, reptiles, fish, insects and the void skin.

## The look

The game is drawn in 3D with flat, clear shapes, seen from above through a long lens. Things are recognised first at the size they are usually seen at, and only then up close.

- **Black outlines:** every 3D model has one of a fixed width on the screen, unless the owner says otherwise (owner). Left out: grass, which counts as part of the ground, and flat cues such as lightning, spells' flashes and sound markers. A creature's outline is one shell grown in the shader by about 2 pixels and pushed back, so it goes round the creature and not round every buckle.
- **Real colours:** tonemapping is off, as it washes out the palette.
- **Camera:** 20° wide, turned, tilted and zoomed by one set of controls on both maps. It tilts from 10° to 85° (18° at the lowest in the Hall). The wheel only zooms in, to 0.3 of the starting distance (owner): zooming out would show the edge of the drawn window.
- **Seen through walls:** creatures and things the character should know of (bags, stairs, doors) show through walls and hills as a flat shape in the colour of how they feel about the player: green friendly, blue neutral, red unfriendly, white for anything else. It is drawn as extra copies of the model with the depth test turned round. Not fading whatever is in the way, because hills and far walls would turn see-through in patches.
- **No discs under creatures** (owner): health bars show by how they feel, and the target's ring lies on the ground.
- **Memory is sepia,** like an old photograph: what was seen before keeps its lightness, loses its colour and is darkened. One function makes it for everything. Not grey, which looked like stone or night.
- **Reduce Motion** stops water, heat haze, swaying and idle movement, and gentles lightning. Walking still glides and actions are still acted, since they tell what is happening.
- **Harm flashes** whoever took it dull red for about a tenth of a second, with the place struck bright red, or all of them for a spell.

### What the browser rules out

The web build runs on WebGL 2: no compute shaders or storage buffers, 16 textures a draw, one directional light. Anything drawn must work within that on every platform, so there is one way of drawing and not two.

**No asset is changed every frame.** Movement is made in shaders from the clock, or by swapping between ready materials. Changing a mesh, material or image uploads it again, which made browsers on tablets run out of memory and close the page.

### Frame rate

The Low and Medium presets draw 30 frames a second and High 60. The choices are 30, 60, 120 and Unlimited. The game changes slowly enough that 30 looks smooth and saves a laptop's battery. In the background it draws once a second unless Keep Drawing is chosen.

### Art

Third-party art may be used under open licences, including those that ask for credit (owner). Everything used is in `ATTRIBUTION.md` and the credits page. Art kept for later stays whole in `spare_assets` and is never shipped.

- **Surfaces:** Poly Haven textures (public domain), fetched and cut to size by an xtask command.
- **Icons:** game-icons.net, drawn from vectors to white pictures so that any colour can be laid over them.
- **David E. Gervais's tiles** remain for the town atlas, and as the icon of anything without a body.

## The world map

- **Inspiration:** Legend (1992), a square slab of land on black with its earth showing and clear bands of colour, but modern and not retro (owner).
- **A window of land:** 400 × 400 points round the player, cut square to the camera, with flat earth faces at the cut edges. Land is built once in chunks of 32 points and the shader throws away what lies outside, so walking doesn't rebuild it. The camera looks at sea level, so the picture doesn't bob on hills.
- **Slopes are shaded strongly,** baked in from the brightest light and worked out again each game hour, on top of real sun or moon light with little ambient light. Without it hills look flat from above.
- **Water is part of the ground:** the land is drawn at the water's surface and coloured by depth. Not a see-through sheet over the sea bed, which tinted the shore green. Beaches are narrow and take the biome's own colour rather than yellow sand (owner).
- **Biomes blend** into each other, and high ground fades towards tundra colours. Snow and ice come only from the climate.
- **Vegetation is painted** by the ground's shader. Woods stand on ground raised by 2.5 units (1.5 more for rainforest), cleared round rivers, roads and places. Not layered shells, which showed as layers, and not single trees, which were too many to draw.
- **Places are small coloured models** on white bases, towns' octagonal. A larger town's lights glow wider at night (owner). World Gates stand 18 points tall, in marble veined with mithril, and turn to face the camera. The player's own marks are flat discs.
- **Figures** stand at their own point, their middle at the ground there (owner).
- **Clouds** are one sheet at the cloud base, soft-edged. Peaks rise through it, land inside it is fogged, and rain falls from its underside.
- **At night** a soft glow keeps the land round the player readable.

## Sites and the wilderness

### Only what is known is drawn

Cells in sight are drawn lit, cells seen before in sepia, and nothing else. The edge of sight is drawn as real lines along walls and corners, through a mask. The game's rules still ask cell by cell: the line is only a drawing.

### Walls in the way

Walls are thin, and only their seen sides are drawn. A wall between the camera and the player is cut down to a quarter of its height (owner) within 2.5 cells of the player, growing back to full height by 4. This is done only in a cone towards the camera, 30° to each side and eased out to 40°, so the rest of a room keeps its walls. The stub is solid. Not half see-through walls, which showed their insides and each other. Town buildings in the way do turn half see-through, as whole houses.

### Other floors

- **Below:** through holes, windows and from walls the floors beneath are drawn as lowered copies, each storey 1.5 walls down and darkened by 0.45 by day and 0.7 at night (owner).
- **Above:** a building's higher floors are drawn raised over it, with a wedge of 120° towards the camera left out so the player's floor can be seen (owner). Roofs lie flat where there is only air over a storey, and battlements stand on its outer walls. A stone gate between two towers is a gatehouse, with the walk carried over its arch.

What may be seen of them is a rule: see [movement and senses](movement-senses.md).

### Stairs

Stairs are 3D models going down through real holes, in seven styles: spiral, turning, ladder, log ladder, rope ladder, slat ladder and knotted rope. Each kind of place has its own few: stone buildings spiral or turning, caves only ladders and ropes. A click on what stands behind stairs passes through their model.

### Ground, floors and furniture

- **Textures** are laid over the world at their real size (a cell is about 1.9 m) and not one a cell, so cells join without seams, with normal maps shaded against one fixed light so relief shows everywhere. Which of its place's textures a site has comes from its position.
- **Underground** each level has a wall and a floor of one kind of rock, picked by its place and depth, natural in caves and dressed in basements. The rocks are data tagged by stone, so that mining can ask for one later.
- **Doors** have leaves. A secret door the player knows of is wall with a black outline.
- **Outside** there are 16 kinds of ground, chosen by the land and blended with ragged edges. They are not tinted by biome.
- **Furniture** uses one grey atlas of woods and stones tinted by its material, so a new wood needs no new picture.
- **Town windows** light up at dusk, not all at once.
- **Puddles and patches of snow** form with the weather outside, for looks only. Lying snow that quietens steps is a rule, in [worlds](worlds.md).

### Water, mud and lava

All four liquids (water, murky water, mud, lava) are drawn by one shader from one table of looks, so another liquid is another row. They flow down the ground's own slope.

Lava is 40% covered by islands of crust. Outside, the weather changes that: up to 20% more in rain, 10% more as it falls from 2 °C to freezing, and thinning to 20% between 30 and 40 °C. Heat haze shimmers over it. Lava's crust still follows the weather under Reduce Motion, but nothing drifts.

The world map's ripples and the water in the Hall's gates are separate, on purpose (owner).

### World Gates' shapes

- **Each of the 8 designs has a frame that follows its arch:** round, pointed or square, in stepped mouldings, with plinths at the feet and caps where the arch springs, as in the logo and banner.
- **Runes run round the arch** on a band of dark marble between two gold beads, on both faces, readable at any zoom, each stroke on a black outline (owner).
- **The openings keep their shapes and width** (owner). The frame round them is 1.38 cells wide, 1.44 at the plinths.
- **In the Hall, gates further off are drawn plainly,** without the mouldings too fine to see from there.

### Broken gates

- **A dark gate burns out from its mithril outwards** (owner): the veins become black cracks and the marble chars from them. The whole gate looks burnt (owner): front, back, sides, top, the inside of the opening, every moulding, and the beads scorched. Its runes stay as readable as ever.
- **In the Hall a dark gate has no water.** On a planet what is left sputters, swelling and dying away in patches over about 4 seconds, with burn marks on the ground and less light. Nothing about it flashes or flickers quickly.
- **As it recovers** the burn draws back into the veins and the water returns, in trickles in the Hall and in larger patches on a planet.
- **Being restored is a moment to see,** once, for whoever is watching: over 6 seconds light climbs the gate and leaves its veins metal again. Under Reduce Motion the whole gate brightens gently instead, and the sputtering is still.
- **For a winner** a dark gate's stone is as burnt, but its water is all there.
- On the maps, as far as the player can see, a dark gate's picture is charred, and a recovering one's down one side.

### Plants and trees

Plants are models made in code from the looks in their data tables: herbs in 12 shapes, fruit plants in 13 families, vegetables in 18 shapes, trees in 27 kinds, fungi by their form. So a herb added by a server's mod has a model without anyone drawing one. Each has four stages, and a few variants chosen by its place. Sizes are exaggerated so that plants can be told apart: fruit is larger than life, and fruit trees are at most 4.4 m so that they don't hide the player.

**Grass** is blades of its own, 48 a cell on High and half that on Low, half as many under trees, thinner with distance and none under plants or fires. It is coloured as the ground beneath, bends away from creatures and sways with the wind. It is built in chunks on the processor, as WebGL 2 has no compute shaders.

### Lightning, fog and the Hall

Lightning is a flash of a tenth of a second with drawn bolts. The Hall of Worlds and The Way Inn stand in a void with a faint, still starfield. The Hall is lit evenly and drawn bent, so that its length falls away.

**Fog** is drawn as three thin slices over the ground (at 0.12, 0.4 and 0.75 of a cell), with drifting wisps, lit by the lights in it and cut at the edge of sight. Not a true volume, which costs too much for what shows from above. Its figures are first guesses. What fog does to sight and noise is in [movement and senses](movement-senses.md).

## Light

All light drawn in sites and the wilderness comes from **radiance cascades**: a picture of the level from above, in which every point gathers light from all round it. Light goes round corners, fades softly and bounces off walls in their colour. The Hall doesn't use it.

- **For looks only** (owner). Whether a cell counts as lit, and who can be seen in it, is decided by the shared rules per cell, which stay the same at any setting.
- **Measured on the ground, not on the screen,** so light doesn't change as the camera turns and a lamp off the screen still shines. The probes are pinned to the world, so light doesn't shimmer when walking.
- **The sky is a source,** so daylight falls through windows and doors. Lava, fires and lit windows glow as areas. Vertex colours only tint and shade.
- **Walls, furniture and creatures** take the light that comes from the side they face. Roofs take only the sky's.
- **Walls bounce light, floors don't.** The bounce comes from the last frame, at half strength.
- **Moving lights** (carried lanterns, spells, missiles) are worked out directly, the nearest 16. As shapes in the picture they broke up into blotches at every size tried.
- **Fog** dims light passing through and scatters some of it, so lamps have a halo.
- **Nothing is quite black:** a surface keeps a tenth of its colour. Brightness is the player's setting.

**Settings:** Low is for phones and is the default there. It has fewer probes, no bounce, no light caught in fog (fog only dims it) and no shadows from creatures. Medium is the default elsewhere. High doubles the detail. There is no higher level: a finer picture made the largest scenes coarser. Where a device can't draw to pictures of decimal numbers, every level falls back to Low in eight bits.

Tried and left out: the "bilinear fix" from the later paper costs twice as much and shows nothing here (it is still a debug switch), and lengthening the rays wasn't needed.

The method is from Alexander Sannikov's paper "Radiance Cascades" and his talk at ExileCon 2023. The bilinear fix is from Osborne and Sannikov, arXiv 2408.14425.

## Shadows

Shadows are for looks only (owner): standing in one hides nobody.

- **Soft patches** lie under everything that stands on the ground, in any light and at any setting. They are what stops things looking as if they float. None lies on water, holes or stairs. A trap never has one, as that would give it away.
- **The sun or the brightest moon** casts true shadows from trees, plants, buildings, walls, furniture, creatures and bags. Their direction is true and their length is capped at 2.5 times the height, or evenings would be all shadow. A shadow takes 0.6 of the body's own light, less under cloud, and moves gently over about a second when the hour changes. Only what is seen or remembered casts one, so shadows give nothing away. A wall cut down for the camera still casts its whole shadow.
- **Lamps** are blocked by trunks, standing barrels, wardrobes and tall racks. Tables and chests are left out: in a flat picture a shadow has no height and would run to the edge of the light.
- **Creatures** block moving lights and fires on Medium and High (owner), up to 32 of them, but never their own light, nor sconces, candles or daylight.

The setting is Off, Low or High, and Off keeps the soft patches. The sun's shadows cost about 0.25 ms or less. What costs most in woodland is the soft patches and the grass: see [optimisations](../optimisations.md).

## Creatures' models

Every creature is a 3D model made in code from its body in the shared rules, so its size, limbs and reach are what the game uses. Models exist for the young, both sexes and any mix of two bodies, with nothing drawn by hand per case.

- **Proportions are measured, not copied:** trunks, heads and legs follow figures measured offline from MakeHuman's meshes (CC0 and CC BY). The game loads no mesh. MakeHuman's code is AGPL and is never copied.
- **The same count of rings on every body** (10 a trunk, 8 a head) so that a shapeshifter can pass smoothly from any body to any other.
- **Smooth bodies, hard gear:** skins are one blended surface, shaded smoothly. What is worn is soft or hard by its make and not by where it is worn: cloth, leather, padding and mail are smooth, while plate, scales and fittings keep their edges.
- **Limits:** an animal's skin takes at most about three times the triangles plain tubes would, and a model is built in milliseconds, so crowds are cheap.
- **Memory:** a model's meshes are kept only on the graphics card, and a model nothing has shown for a minute is dropped, so a phone or tablet can hold a room full of people. Native builds take graphics memory in small blocks (`MemoryHints::MemoryUsage`).
- **Turning:** a creature turns to its new heading at two turns a second, at once under Reduce Motion.

### Animals

The figure at normal zoom comes first: the rump, hump, neck, ears and tail that tell a goat from a sheep. Faces, hooves and markings are for looking close. A sex may have its own tail, horns or neck. Markings are one second colour laid on regions of the coat (belly, face, legs, patches, spots, stripes), and are part of the animal's look, so they are the same for everyone.

### People

- **One smooth skin** from the crown to the ankles, kept inside the outline that clothes are made to fit. The body is shaped by carving away, never by adding, so nothing shows through clothes: a test allows at most 4%, mostly at necklines.
- **Plain like a shop dummy,** in white underwear: shorts for all, and a short top for women (owner).
- **The sexes differ modestly** in build and face. Neutral is half way. Dwarf women have no beards. Clothes have one cut for everyone (owner).
- **Peoples differ** in build, face and stance: an orc's heavy jaw and stoop, an elf's narrow face and long ears.
- **Hands** open or close round what is held. They are one bone.
- **Beast peoples'** skulls stay inside a person's, so helmets fit, and only the muzzle reaches out. Tails of upright peoples are held out behind them (owner).

### What is worn and held

What a character wears is drawn on them, on others' screens too. Covered things are not drawn. Underclothes are tucked in, belts draw clothes in, and clothes lie inside armour only where armour is worn. Hair is cut at a helmet's rim (owner), and a mail curtain or coif hides it. Weapons are held as they are used, shields in the left hand, with sheathed weapons at the hips and larger shields on the back.

A weapon's hidden part is never drawn, in the hand or in a picture, nor sent to anyone else: see [combat](combat.md).

### Other creatures

Birds, bats, reptiles, dragons, snakes, fish, oozes, floating eyes, insects, spiders and scorpions, and the void skin that draws any creature jet black with stars in it, are described in [creature models](../creature-models.md).

## Animation

Poses are worked out in code each frame and bent by the graphics card. There are no animation files, because the bodies themselves are made in code.

- **Walking goes by distance, not by time,** so feet never slide at any speed. A body's gait follows from its legs, not its kind: two legs swing their arms, four walk or trot, many go in waves, birds bob their heads, and taurs do both. Snakes wind, fish beat their tails, and flyers beat their wings.
- **Layers:** walking, then an action over the arms and trunk, then a flinch when harmed. So someone can strike while walking.
- **Everyone in sight is seen acting:** swings by weapon and hold, shots by weapon, blocks, bites, crafting, felling, picking, eating, butchering, sitting on seats. The server tells whoever can see them that it has begun.
- **Casting shows the spell:** each effect is a flourish and each where shows how it is sent, step by step at the server's own times.
- **Reduce Motion** turns off idle breathing, swaying and tail swishing only (owner).
- **The dying** collapse where they stand and lie there as the body to be looted. Insects and spiders end on their backs.

## Item pictures

Every item's picture is its own 3D model, drawn once off the screen and kept: what a sword looks like in the bag is what it looks like in the hand. Many are drawn together on a page to save time, each with a black edge. A picture is kept by its look, so things that look alike share one. A character's own picture leaves out what they hold, as fitting in a long weapon would shrink the body. Its colours and shape come only from what is saved with the item.

- **Pictures never move by being drawn again.** A liquid's shimmer, wear, warmth and progress are laid over them (owner), which costs next to nothing.
- **Nothing is hidden behind a picture:** an item never shows a secret its owner hasn't learnt.
- **Quality** shows as contrast and shine on metal. Gems go the other way: the better, the softer and broader the shine (owner).
- Pictures are not kept on disk. It was measured and saved too little: see [optimisations](../optimisations.md).

## Sound

Sound is only ever the client's: it is never part of the game's state. There is one exception. The server tells a player of sounds their character hears but can't see the maker of, naming the kind of sound and never who made it.

Development builds are silent unless asked (`HOW_SOUND`). `HOW_MUSIC` turns off music alone. Volumes start at General 100, Music 60, Effects 80, Ambience 60 and Interface 50, each with a mute.

### Music

Music is medieval and played live by the client from notes and a set of instruments, not from recordings. That is what lets it change with the place and the danger, and it takes far less to download: 13 MB of instruments, fetched only when music first plays.

- **Tunes** are 23 medieval melodies from sources out of copyright. Few instruments play: a melody, a second player, a drone and a drum. Larger towns have more players.
- **By place:** the Hall, The Way Inn, the world map, sizes of town, kinds of site, and the wilderness by climate, day and night. A place without its own borrows a near one's. After 1.5 s somewhere new, the music changes at the next bar line with a short link.
- **No silences** (owner): each tune plays twice, then links into the next.
- **In a fight:** when the player is attacked there is a stinger, the tune speeds up by a fifth over a bar, and a drum pattern and louder drone join in. Ten seconds after the last blow it eases back over two bars. A second fight within 30 s has no stinger. The inn and the world map have no fight music.
- **Mods** may add tunes and playlists, on native clients only.

In a browser music has its own output, filled 0.4 s ahead, as the game's frames are too uneven to feed it directly. Not an AudioWorklet, which would need a nightly compiler and special server headers. OxiSynth was passed over for its LGPL licence.

### Sound effects

Something happening asks for a sound by a dotted key, such as `combat.hit.cut.metal`. The sound banks answer with a file for that key, or for its nearest parent that has one, or with silence. So every event has its hook before there is a sound for it, and a mod can add or change one by naming it. The keys and how to write a bank are on the [sound](../../sound.md) wiki page.

- **Channels:** Effects, Ambience and Interface, each with its own volume. The player's own steps are Ambience, as hearing them all the time tires, but Effects while they sneak, when they matter (owner).
- **How loud:** by the same rule creatures hear by, so walls and doors muffle. The loudest of what the player, their companions and their group within 20 cells hear is played. Other sounds fade out by 30 cells.
- **Limits:** 4 at once of a key and 24 in all.
- **Sound markers** show where a heard sound was made, as a white ring with waves, as strong as it was heard. They fade in a second, and sit at the edge of the screen when the place is off it. The setting is Off, Only Sneaking or On, and starts On. The noise of crafting has none.

## Decided, not built

- **Darker caves** (owner): away from lamps a cave is still too bright.
- **Fingers with bones,** so that casting can use the hands. Until then arms and trunk do the work.
- **Sounds still without files:** criticals, defending, kills, bleeding and poison, most work, and dust and spores bursting. Their hooks are in place.
- **More tunes:** more in the Lydian and Phrygian modes, more Cantigas, the Danse Royale and La Manfredina, all of which need careful reading of their sources.
- **More colours a marking:** a fox's black legs beside its white chest, a tiger's white face, wild dogs' patches. Now a marking has one colour.
- **Eye colour** as part of a character's look.
- **Shadows for figures on the world map,** which have none. Mountains would have to cast them too. Unsettled: the owner is to decide.
- **Trees and plants taking shadows,** as well as casting them.
- **Lava's crust near a volcano** thinning with the ground's own heat.
- **Murky water and mud:** both are drawn, but nothing places them yet. Pools don't get deeper towards the middle.
- **Buildings from above:** pitched roofs, a castle's wall walk, dark rooms set back behind windows and black windows on other floors.
- **Floors that differ** from room to room in The Way Inn.
- **Biomes' hues turned per world,** so that planets look less alike.
- **Models by artists** for places on the world map, instead of the ones made in code.
- **Pictures of quests' keepsakes and creatures' parts:** all keepsakes share one, and the parts have none.
- **Actions with the right tool in hand,** mobs at work, and a crossbow's spanning tool being used.
- **Missing creatures,** such as dragons, after the ones that exist look right.

Not checked yet by anyone: how the music and sounds are to the ear, what light costs on phones and in browsers, and fog's figures.

## Where to look

- **Changing a model:** [models how-to](../client/models-howto.md), [item_art](../client/item_art.md), [shared: body](../shared/body.md), [creature models](../creature-models.md).
- **The maps:** [view3d](../client/view3d.md), [world_map](../client/world_map.md), [dungeon_map](../client/dungeon_map.md), [surface_style](../client/surface_style.md), [plants](../client/plants.md), [hall_view](../client/hall_view.md), [inn_glints](../client/inn_glints.md), [starfield](../client/starfield.md), [lightning](../client/lightning.md), [planet_view](../client/planet_view.md), [entities](../client/entities.md), [ground](../client/ground.md).
- **Light and movement:** [radiance](../client/radiance.md), [animation](../client/animation.md), [damage_numbers](../client/damage_numbers.md).
- **Sound:** [sound](../client/sound.md), [music](../client/music.md), [sfx](../client/sfx.md), [sound_marks](../client/sound_marks.md), [shared: sound](../shared/sound.md), [shared: noise](../shared/noise.md).
- **Research and measurements:** [music](../research-music.md), [creatures](../research-creatures.md), [optimisations](../optimisations.md).
- **Tools:** the xtask commands for textures, icons and shapes in [project](../project.md), checking looks with [dev_tools](../client/dev_tools.md) and the [debug API](../debug-api.md).
- **Wiki:** [sound](../../sound.md), [the client and its settings](../../client.md), [weather and fog](../../weather.md), [credits](../../credits.md).
