# Crafting

How things are made: the rules every craft shares, then what each of the eight crafts adds (Alchemy, Woodwork, Leatherwork with tanning, Tailoring, Smithing, Jewellery, Glassblowing, Pottery). See also: [items](items.md) (durability, repair, value), [food and gathering](food-gathering.md) (Cooking, felling trees, fermenting), [characters](characters.md) (skills), [combat](combat.md) (what weapons and armour do), [magic](magic.md), [the interface](interface.md) and [The Way Inn](way-inn.md).

## The shape of every craft

A craft is one ability that opens one panel. The player lays out a row of steps, each step a tool, fills the boxes under each, and sees what one run makes at its least quality, with its chance, before pressing Start. Nearly every amount, waste and time here is a first guess waiting for play.

- **Both sides use the same rules.** Every sum is a whole-number function in shared code (`shared::craft` and a module per craft). The panel previews with it and the server checks each run with it, so a run makes what was shown unless a roll says otherwise. The server alone rolls chance and luck.
- **What a design leaves open is rolled from what goes in** (a blade's exact length, say): from the pieces used and how much of each there is. The roll decides the weight, and so whether there is enough material. Not a fresh random id, because the panel could then show another item than the one made. Not a check for the heaviest it could be, because that refuses pieces that are enough for most. The next run, from what is left, rolls anew.
- **The count repeats runs, not batches.** Each run is checked, timed and rolled on its own, and the rest stop cleanly when something runs out. Moving or being harmed calls them off.
- **A failure uses up what the run took, but still gives practice.** Exceptions: a failed glassblowing or pottery run takes only half of each thing, the half kept rounded down (owner); a smith's blank being finished comes back a quality step poorer, a failed reset of a ring or necklace changes nothing, and gems waiting to be set are never lost.

One row of steps is the rule (owner). Only Cooking and Jewellery have two rows that join.

## Skills and tools

- **A sub-skill per tool** (owner). Each craft is a branch under Crafting, with a leaf per tool, learned on first carrying the tool. Tools that are part of a bench, such as the Lathe, are no items, so their sub-skills are learned by working there. Smithing is the one exception, below.
- **Practice** is 8 to each step's sub-skill every run, whatever comes of it (first guess).
- **Tools are real items with quality.** The best usable one counts, the bench's before the carried ones. A worn tool works a quality step worse, a broken one not at all ([items](items.md)).
- **Reuse before inventing.** Woodwork's Axe is any one-handed axe, its Mallet and the smith's hammer are [blunt weapons](../shared/blunt.md), and Jewellery shares Smithing's Crucible and Draw Plate. Different tools get different names: the alchemist has a Cupel, the glassblower a Blowing Iron.

## Chance

The chance of a run is 100% plus the craft's skill percent, halved once for every step beyond those allowed. Steps allowed are the square root of the skill percent, rounded up, and at least 1: one untrained, 10 at 100%. Each craft adds halvings of its own. So a single step always works for anyone, and skill buys longer processes.

## Quality

The least quality, which the panel shows, starts from the poorest of the materials and is moved by whole steps:

- steps × the mean cube root of the sub-skills used ÷ 10. The cube root of a skill percent runs from 0 to 4, so many steps by a practised hand raise quality;
- each tool's own quality: a tenth of a step for each quality above Common, a tenth less for Poor (first guess);
- a tenth more on those two at a crafting bench (owner);
- what the craft itself adds or takes, such as a quench.

The skill and tool part counts only when the chance is at least 100%, though a shortfall from Poor tools always counts. A success may then be lucky: 1% of the time one step better, 0.1% two. No craft makes an Artifact. Alchemy starts from purity instead of materials.

## Materials by weight

In-between materials are **stock**: ingots, leather, cloth, thread, wood, raw fibre, abrasives, glass and clay. Each piece is one item with its own grams (owner), because pieces are partly used; a counted stack could not be. Pieces alike in everything join into one, but only while the joined piece keeps the same cells, so nothing in a grid has to move.

A run takes the finished item's weight plus the craft's waste. Some waste comes back: kindling, offcuts of cloth, broken glass.

A thing made in stages is a **work piece** in between: a blank, or unfired Greenware. It keeps the whole history of its steps, tools and materials, so the finished quality counts every step since the first. A piece is finished only into something it holds the metal for.

## Drafts and options

To make a designed thing a player first writes a **draft**: the kind, its size, and any options. Drafts are kept in the recipe book, 100 a craft, so one craft never pushes out another's. Each craft names the tab itself (owner): Plans in Woodwork, Templates in Leatherwork, Designs in Tailoring and Jewellery, Patterns in Smithing, Forms in Glassblowing and Pottery, the Codex in Alchemy.

- **Anyone may draft anything.** A draft beyond the crafter's skill shows a note and is never locked.
- **A draft's page offers only what its craft can make:** the options one of its tools decides, and the constructions of armour it works. A mail coat's links or a scale coat's scales are offered once its construction is chosen.
- **Options belong to tools** (owner). Each is decided by the one tool that would really do it: the anvil a blade's shape, the vise an armour's style. An option whose tool isn't in the row is left to chance rather than refused.

## Quenches and finishes

A craft's last step may take a bottle, given back empty. A **potion** leaves a weak lasting bonus on the item: its strongest lasting effect at a tenth of what drinking it gives, while worn or held (first guess). The item then counts as magical. It is weaker than any future enchanting is meant to be. Water, brine and oil leave no bonus, though in Smithing the liquid also decides how the metal hardens.

## Benches

A crafting bench is furniture that holds one craft's tools, 1 to 3 cells long against a wall.

- **Using one** needs reach and facing. Anyone may use it or take its tools, which never reset. It holds one tool of a kind, and a second swaps with the first. It has one refusal for everything and never says what it would take (owner), so finding out is part of play.
- **Fired benches** (the Forge, the Jeweller's Bench's furnace, the Glass Furnace, the Kiln, and Cooking's hearths) are lit and fed with kindling by Make Campfire. Castles and forts keep their Forges lit; the other crafts' are lit for the work.
- **Towns** lend virtual benches at their doors: always lit, Common tools, nothing to take. Every town has a workshop for Woodwork, Smithing, Leatherwork and Tailoring. Jewellery, Glassblowing and Pottery need the town to have a Jeweller or Gem Cutter, a Glassworks, or a Potter.
- **Generated benches** stand in rooms, at most one of a craft for every five floors of a site, stocked once with the fewest tools that make them useful.

Alchemy has the Alchemy Bench; Woodwork the Workbench with its own Lathe; Leatherwork the Tannery with its Vat and the Leatherworker's Bench; Tailoring the Spinning Wheel, the Loom and the Tailor's Table; Smithing the Forge; Jewellery the Jeweller's Bench and the Lapidary Wheel; Glassblowing the Glass Furnace; Pottery the Potter's Wheel and the Kiln. Every herbalist's hut has an Alchemy Bench and every castle and fort a Forge; the rest are by chance and kind of place (first guesses), listed in [the bench context file](../shared/crafting_bench.md).

## The panels

All the crafting panels, Cooking's and Magic's too, share one look and way of working (owner). Every step has one kind of box that takes anything the step uses, and a refused drop says why. Each is a moving panel, not a dialog, so the Character panel stays open beside it to drag from, and each keeps its own document, so several can be open together.

Inputs must be carried, with two exceptions: Woodwork takes wood lying in reach, because logs are too heavy to carry about, and an abrasive may lie in the Lapidary Wheel.

## Hirelings at a craft

Every crafting panel has a Worker: the player, or one of their hirelings ([social](social.md)). A hireling works by the same check and the same run as a player, with its own skills, tools, materials and practice. The order names the owner's things as samples, and the hireling uses its own that match them in everything but quality, condition and amount, the best quality first (owner). It walks to the bench its owner faces; one at The Way Inn works where it stands, with no bench or fire.

## Alchemy

Alchemy turns herbs and fungi into potions, ointments and poisons, and makes dyes, ink, alum, salt and pure alcohol. The effects come from [the herb data](../shared/herb.md). Not an ability for each action, because one process chained from apparatus lets the player see the result before starting. Press Oil and Collect Water, which fill bottles, are the exceptions.

### What goes in

The server decides which **water** a bottle holds by where it is filled:

- Cave Water, underground: harmful doses a quarter stronger.
- Moon Water, outside with no sun up and a moon: helpful ones a quarter stronger.
- Salt Water, from the sea: takes away the strongest helpful one.
- Rain Water, outside in steady rain facing no water: takes away the strongest harmful one.
- Dirty Water, from mud or murky water: the product is Poor whatever the luck. A Retort of nothing else, then a Filter with no Powder, turns it back into plain Water (owner). Cooking, fermenting, cordial and yeast refuse it, and it leaches no Alum (owner).
- Plain Water, anywhere else: no effect.

**Oils** strengthen a row of the attributes by a quarter: Grain Oil the Body, Nut Oil the Mind, Seed Oil the Spirit, and Neutral Oil (from other vegetables) none. Health counts as Body and Mana as Mind. A boost is always at least one step.

### Apparatus

- **Mortar and Pestle** (Grinding), first step only: different herbs, one of each, dry into a Paste, with oil an Ointment, with pure alcohol a Tincture (100 ml of liquid, no row boosted, every dose 5% stronger).
- **Retort** (Infusing): up to five 100 ml bottles, each acting in turn on what came before, then one solid.
- **Alembic** (Distilling): boils a liquid down by the strength of the alcohol fed to it, wine to half, pure alcohol to an eleventh, never under one bottle. The doses stay, so fewer, stronger potions.
- **Cupel** (Calcining): anything into a Powder at three quarters strength, driving off all liquid.
- **Filter** (Filtering), with a Powder: an effect in both adds, an effect in only one is taken out.
- **Pelican** (Circulating): only purity, 20% better for each one used.

Only an ointment can be rubbed on, for a quarter of its strength. A harmful Paste coats weapons and ammunition ([combat](combat.md)).

**Solids** for the Retort: Salt leans the mixture to the Body, Sulphur to the Mind, Mercury to the Spirit (its row a quarter up, all else a quarter down). A Carrot turns helpful Perception into **Darkvision** and takes every other helpful effect away. Transformations are a table, and a magical effect is a stat like any other, so new magical potions are new rows, not new rules.

Darkvision sees 2 cells a step plus one for each quality above Poor, at most 24, counted from nothing (owner), as no one carries a light without a lantern.

### Doses

- A herb gives its change × its potency, at most the square root of Alchemy% + 1 steps an effect. Doses of a stat add up, opposites cancelling, to at most four times that. No later step takes a stat past that cap, nor does a stored mixture count for more than its user's own cap (owner).
- **Herbalism** cuts unwanted effects: the wanted way is that of the strongest dose, and the cube root of Herbalism% steps come off the others.
- A mix may have 4 herb kinds plus the cube root of Alchemy%. Each kind over that halves the chance.
- Everything stays at full strength between steps. Only the end product is diluted, once, over its 100 ml bottles, so more water makes more, weaker bottles.
- A potion forms only if a dose reaches 4 steps, and keeps doses of 2 or more. If none forms the ingredients are gone.

### Purity, quality and length

Quality comes from **purity**: the strongest dose less the next strongest, in steps, whichever way each goes. Under 9 is Poor, 9 Common, 15 Uncommon, 21 Rare, 27 Epic and 33 Legendary. Pelicans and an Alchemy Bench raise the score before it is read. A stored Paste or Ointment used to start a process is old and costs a quality step; a Powder never goes stale.

A potion lasts by quality alone: Poor 30 seconds, doubling each step to 16 minutes for Legendary.

### Drinking

Each attribute a potion changes is an effect of its own, a point a step, so a new potion replaces only the stats it shares with the last. Health and Mana come at once, 5 a step. The same combination of stats and signs can't be drunk again for 30 seconds; different ones can be chained.

### Knowing

An effect shows as Unknown until the character knows it on every herb that gives to it. Each success teaches one: the strongest unknown effect of the product, on the ingredient that gave most to it.

The Codex keeps **formulas** by kinds of ingredient rather than particular stacks. Any process the rules accept can be written, made or not (owner). 100 are kept, apart from other crafts' recipes.

### Pure alcohol, salt, dye and ink

- Drinks distilled with something strong enough to reduce them give **pure alcohol**, a bottle for each 100 ml left, holding 10 ml of alcohol. Put back in a Retort, a bottle counts for that same 10 ml, so distilling it again never makes more (owner). Salt Water distilled leaves **Salt**.
- **Dyestuffs** ground with a bottle of water, then drawn out by water in a Retort, make **Dye**. Grinding with water is what marks it as dye, so dye plants still make potions dry, with oil or with alcohol. Several colours average, and Alum fixes one that wants a mordant. Only a Pelican may work it further.
- Dye poured into dye blends by volume, with no chemistry (owner). One unfixed dye makes the whole unfixed (first guess).
- **Alum** comes from Alum Stone leached in a Retort and distilled. **Oak galls** ground alone make **Ink**, for [spell scrolls](magic.md).

## Woodwork

Seven tools: Saw (Sawing), Axe (Hewing), Froe (Riving), Drawknife (Shaving), Chisel (Carving), Lathe (Turning) and Mallet (Joinery, which joins the parts and does everything at a fire: bending, hardening points, toasting casks). An auger and a plane are folded into the Chisel and Drawknife (owner).

**Cutting up wood** is one step with no plan. A Saw makes Boards from a log (60 to 80% of it, by skill), a Froe splits it into Staves or Billets (50 or 60%), a Drawknife shaves those into Shafts (60%).

**Green wood** (owner): wood from a player's own logs is green and seasons on world time wherever it lies, a game day for each 5 mm of thickness: a plank 5 days, a log 60. Whether wood is green is worked out from the day it was cut, never saved. Furniture, casks and bows from it are a quality step worse. Things made from riven wood are a step better, as are points hardened at a fire.

**The Lathe is only at a Workbench, and nothing better than Rare is made away from one** (owner).

It makes bows, arrows, casks, bowls, clogs, wooden clubs, staves and shields, and every wooden piece of furniture. **Casks and furniture are built of many pieces:** each box names one piece, and more like it, carried or lying in reach, are used as needed, so every size of cask comes from riven staves. Anything else is made from the piece put in, and takes more like it only when that is too small: a dozen arrows, a giant's bow. A campfire within two cells of a Workbench counts as a fire there. Joinery also fits **Smithing's parts**: heads onto hafts, hoops onto casks, bosses onto shields. A lock, hinges or corner plates make a thing a step better.

**Furniture** is an item for each kind of piece that players can put down only in their own room at [The Way Inn](way-inn.md). Generated furniture is never taken (owner).

## Leatherwork

**Tanning is one step and a wait** (owner). A hide that hasn't rotted goes into a Tannery's Vat, and what goes in with it decides the leather:

- Tanbark: Leather, 72 game hours, half the hide's weight kept.
- Alum, Salt, Flour and Egg: Suede, 24 hours, 45%.
- A brain, oil or fat: Buff Leather, 12 hours, half.
- Alum on a pelt: Fur, 24 hours, 60%.
- Ash: Rawhide, 6 hours, 45%; or Parchment when asked for, 30%.

Any other mix is refused. The wait runs on world time, and a Vat holds four hides. Tanning never fails; skill shows in the quality. Amounts and waits are first guesses.

**Goods** use four tools: the Round Knife (Clicking), Awl (Stitching), Last (Moulding) and Stamps (Tooling). The product must be mainly leather (owner), from footwear, belts and bags to brigandines, sheaths and pets' tack. Armour can be hardened on the Last with hot water. Leatherwork also cuts **straps** for plate armour and **cords** for necklaces.

## Tailoring

Six tools: Cards (Carding), Spindle (Spinning), Band Loom (Weaving), Vat (Dyeing, fulling and felting), Shears (Cutting Out) and Needle (Sewing). With no design a row works stock; with one it makes a garment.

**From fibre to cloth.** Fourteen fibres are each easy or hard at each stage. A stage a fibre makes hard halves the chance until that sub-skill reaches 8%. Combing gives finer thread than carding but leaves a quarter as tow, which only spins coarse.

**Benches add what tools can't** (owner). A carried Band Loom weaves only narrow cloth, good for belts and neckwear. Wide cloth, velvet, brocade and damask need a Loom. A Spinning Wheel is three times as fast as a Spindle and finer. Either is enough by itself, as a Common Band Loom or Spindle that never wears; a better one of the player's own still helps (owner).

**Colour.** Stripes, checks and tartan come from thread of two colours. Fibre, thread, cloth or the finished garment can be dyed in a heated Vat, a ml of dye for 2 g. An unfixed dye costs a quality step.

**Garments** take their cloth's weave, pattern and colours. 15% of the cloth comes back as offcuts, as good as the poorest piece cut. At most four pieces go into one garment. Padded armour is Tailoring's, quilted at the Needle; how well it is made shows only in its quality (owner).

**Dividing line** (owner): cloth, felt, fur linings and padding are Tailoring's; leather garments, leather armour and brigandines are Leatherwork's.

## Smithing

### Skills and steps

Smithing's sub-skills are its own (owner), because a smith's tools all call on the same few abilities. Three are general, and every step draws on one or two: **Precision**, **Power** and **Endurance**. Three are for what is made: **Weaponsmithing**, **Armoursmithing** and **Blacksmithing**. A pattern beyond the last kind halves the chance.

There are eleven steps: Forge, Weld and fold, Swage, Raise, Draw, Weave mail, Harden, Sharpen, Finish, Fit and Found. Hot ones need a lit Forge, as a campfire is too cool, with a smith's hammer and tongs carried. There is no temperature game: skill stands for judging the colour.

The Anvil, Slack Tub and Grindstone work only on a Forge. A carried **Small Anvil** takes pieces of up to 500 g.

### Metals

Each metal asks a Smithing percent, and working below it halves the chance: tin and lead 0, copper 5, gold and silver 10, zinc and brass 15, bronze 20, iron 25, steel 40, mithril 70, adamantine 90. Mithril also needs tools of at least Rare, adamantine at least Epic and an always-lit Forge (owner).

- Steel, mithril and adamantine harden by **quenching**. Copper, its alloys, gold and silver harden by **cold work**, a quality step better, but crack after three cold working steps with no hot one between. Iron does neither.
- **The quench:** brine is worth two quality steps; water, oil or a potion one. It fails 33% of the time in brine, 25% in water and 15% in oil or a potion, falling to none at full Precision. A failed quench only leaves the blank a step poorer, to be finished again (owner). The hilt goes on after the quench, as history has it (owner).
- **Alloys** are cast by a Found step: bronze from copper with 5 to 25% tin, brass from copper with 10 to 40% zinc, steel from iron with a piece of kindling a kilogram.
- **Pattern welding** folds two ingots into one named for the stronger. Its strength is the two by weight plus a little a fold, up to 20 folds, and a weapon made from it hits with that strength. Copper alloys weld weaker, but are worth more for their looks. The pattern belongs to the metal, not to a decoration (owner). At least a quarter must be the stronger metal (first guess), what is made of it is priced by both metals, and no craft takes it as one pure metal.

### Shaping, then finishing

An ingot is shaped into a blank, which a second process finishes:

- **Blade** (Forge, Swage), then at least Sharpen and Fit: knives and swords.
- **Sheet** (Forge), then Raise and Fit: plate armour of every kind.
- **Rings** (Draw), then Weave mail: mail, with ring mail sewn at Fit.
- **Scales** (Forge, Swage), then Fit: scale and lamellar. Dragon scales, from a dragon's body, need only Swage and make only scale.
- **Head** (Forge or Found): weapon heads, metal blunt weapons, arrowheads.
- **Bar** (Forge or Found): tools, hardware and other parts.

Fit joins what isn't metal, by weight: a grip of wood and leather, straps and rivets for plate, leather or cloth backing for scale, laces for lamellar. Weaving mail is slow on purpose, up to 30 minutes.

A **key** can only be filed to match a key the smith carries, never a door, so smithing opens no lock whose key was never found.

### The production line

The owner wants crafts to depend on each other. Axes, spears, polearms, maces and hammers leave the forge only as **heads**, for Woodwork to haft. Buckles, rivets, arrowheads, cask hoops and the like are parts for other crafts too. A part keeps its metal, quality and any quench bonus, and a head already is the whole weapon it will become.

## Jewellery

Eight tools: Crucible (Casting), Draw Plate (Wiredrawing), Jeweller's Hammer (Forming), Pliers (Linking), Blowpipe (Soldering), Graver (Engraving), Burnisher (Burnishing, which sets gems) and the Lapidary Wheel's own Lap (Gem Cutting).

**Two rows and one join.** The top row works a ring's band or a necklace's strand, the bottom row what hangs from it. A leather cord is a strand with no work of its own, so it goes straight into the joining step. A Blowpipe or Pliers step joins them, and every step after works the joined piece. The Crucible needs a lit Jeweller's Bench or a Forge; the Blowpipe takes any flame.

**Gems.** A rough stone is cut on the Lap with an abrasive that is used up. Emery cuts up to topaz, cuts ruby and sapphire slowly at half the chance, and never cuts diamond; Diamond Dust cuts everything. A faceted stone comes out a size smaller, a cabochon the same size, and never better than the rough. Settings are made round the gems given, so crafting never makes a stone out of nothing. Stations' settings are cast with their chain, so one cast plain hasn't the metal for them. The Burnisher alone takes the gems out of any ring or necklace and sets others.

Crafted rings may be of any metal; rings found or sold stay copper, iron, silver or gold (owner).

## Glassblowing

Five tools: Glass Pot (Melting), Blowing Iron (Blowing), Jacks (Shaping), Pontil (Finishing) and the furnace's own lehr (Annealing). All of it needs a lit Glass Furnace or a town's Glassworks, as nothing else is hot enough.

**Melting** is one step with no form: Sand with a flux, which decides the glass. Ash makes green forest glass, Soda clear glass, a Lead ingot crystal. Soda glass wants as much Lime as Sand. A colourant colours a kilogram, and gold gives ruby in crystal only. Crystal and opaque white halve the chance, ruby quarters it.

**Blowing** goes in a fixed order: Blowing Iron, Jacks, Pontil, lehr. A mould replaces the Jacks at a quality step's cost. Leaving out the lehr halves the chance and costs a step. Green glass is a step plainer.

It makes bottles, drinking vessels, jugs, flasks, and Alchemy's Retort, Alembic and Pelican.

## Pottery

Five tools: Wedging Wire (Wedging), the wheel (Throwing), Turning Tool (Turning), Glaze Mop (Glazing) and the kiln (Firing).

**Forming**, at a Potter's Wheel, turns clay into Greenware. The clay is Earthenware, Stoneware or Porcelain, the last a quality step better. The first two want Sand or Grog as temper. Unwedged clay halves the chance and costs a step.

**Firing**, at a lit Kiln, gives a plain pot from one firing, a glazed one from firing, glazing and firing again, or salt thrown into a second firing. Glazes are lead (amber, or green with copper), tin, ash, salt and celadon; salt and celadon only suit stoneware and porcelain. An unglazed vessel or an ash glaze is a step worse, celadon a step better.

It makes drinking vessels, jugs, bowls, mortars, and the Cupel and smith's Crucible, which take Grog only and are never glazed.

**Nothing waits** in either craft (owner): drying and annealing are longer steps inside a run, not items left waiting.

## Decided, not built

- **Learning the crafts.** Everyone has every craft ability for now. Alchemy should be learned once something can teach it, and the others were given out for the same reason.
- **Masonry:** stone furniture (tables, benches, hearths, fireplaces) as another craft, with a plan of its own.
- **Alchemy later:** choosing the effects wanted and being shown known herbs that make them; Meltwater, once snow or ice can fill a bottle; more magical potions, after research; steps timed by the suns and moons; scrolls of alchemy formulas.
- **Gathering what is only sold:** indigo, safflower, oak galls, orchil, kermes, cochineal and murex purple; shearing wool and growing fibre; simple mining of ores.
- **Knitting and nålbinding** as a hobby anyone can do by a fire, not part of Tailoring.
- **Charcoal** in place of kindling, for forges and steel.
- **Glass and pottery later:** lantern panes, beads and tiles.

Known gaps in what is built, not settled in detail:

- Woodwork: taps' brass spigots, and shields' facings of hide or leather.
- Smithing: nothing makes pewter or its vessels; plain tools keep no metal of their own; a pattern-welded weapon has a plain one's name; brigandines' plates are hardened leather until there is a metal plate part.
- Tailoring: nothing wholly of fur; cloth stored in a Tailor's Table can't be used from there; near a bench only a campfire heats the Vat, and a lit hearth is to as well (owner).
- Alchemy: dye formulas can't be written in the Codex.

## Where to look

- Shared rules: [craft](../shared/craft.md), [stock](../shared/stock.md), [crafting_bench](../shared/crafting_bench.md), [ware](../shared/ware.md), [recipe](../shared/recipe.md).
- Alchemy: [alchemy](../shared/alchemy.md), [brewing](../shared/brewing.md) (dose and quality sums), [potion](../shared/potion.md) (liquids, Press Oil, Collect Water), [dye](../shared/dye.md), [dyestuff](../shared/dyestuff.md).
- Crafts: [woodwork](../shared/woodwork.md), [tanning](../shared/tanning.md), [leatherwork](../shared/leatherwork.md), [tailoring](../shared/tailoring.md), [fibre](../shared/fibre.md), [smithing](../shared/smithing.md), [part](../shared/part.md), [jewellery](../shared/jewellery.md), [glassblowing](../shared/glassblowing.md), [glass](../shared/glass.md), [pottery](../shared/pottery.md), [clay](../shared/clay.md).
- Panels: [craft_panel](../client/craft_panel.md) and [crafting_bench](../client/crafting_bench.md), with a file named for each craft beside them.
- Research: [herbs](../research-herbs.md), [tailoring](../research-tailoring.md), [smithing](../research-smithing.md), [jewellery](../research-jewellery.md).
- Players' pages: [Alchemy](../../alchemy.md), [Woodwork](../../woodwork.md), [Tailoring](../../tailoring.md), [Smithing](../../smithing.md), [Jewellery](../../jewellery.md), [Glassblowing](../../glassblowing.md), [Pottery](../../pottery.md).
