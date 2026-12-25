# Food and gathering

What grows and how it is picked, eaten and cooked; felling trees and lighting fires; casks, drinks and alcohol. See also: [crafting](crafting.md) (Alchemy, Woodwork, Leatherwork), [mobs](mobs.md) (animals and butchery), [items](items.md) (condition, decay, value), [places](places.md) (farms, towns, mills, tavern furniture), [quests](quests.md) and [social](social.md).

## Ideas shared by everything here

- **Foods are tables of data.** 98 herbs, 95 fruits and nuts (plus the fruits of 6 herbs), 87 vegetables, pulses and grains, and 111 fungi (12 of them invented) are built into both client and server. Each family has its own table and item kind, not one big food table, because their rows need different things: grain has flour yields, fungi poisons and lookalikes.
- **Only herbs can be changed by a server's mods.** A server's mods folder adds or replaces herbs, and each client is sent the table. Saves and messages always name a thing by its key, never by its place in the table.
- **Nothing gathered has a rolled quality.** A herb's quality is its plant's rarity: Common, Uncommon or Rare (owner). Fruit, vegetables, fungi, eggs, flour, logs and kindling have none. Skill gives more items, not better ones.
- **Gathered food is counted.** One item is one piece, a handful, a sheaf, or a whole big one cut into servings when eaten. Each has its own look seed, which stacking ignores.
- **Most food rots**, at a pace set by warmth: see [items](items.md). At Common, meat lasts 2 days, dishes 3, fruit, vegetables and fungi a week, herbs 2 weeks and eggs 3 (first guess). Flour, yeast, casks and vessels never rot.
- **Two kinds of clock.** Plants and trees go by the world's clock, where a day is 24 real minutes and pausing the server stops it. Yeast, casks, resting food and rot go by playtime while carried and by real time while on the ground. They are worked out when someone is near, not ticked where nobody can see.
- **A "game day" of drinks and ageing means one real hour** (owner), not a day of the world's clock. The second is called a "world day" here.

## Where plants grow

Growth is worked out from the world's clock and each plant's own starting phase, so the only thing saved is when a cell was last picked. Where plants stand is no part of a map generator's version, so changing a table moves plants without breaking saved maps. A cell holds at most one plant. There are no seasons.

- **Herbs** grow wild by biome and yearly temperature, in clumps of up to 5, about two clumps every three world map points (first guess). Commoner ones come up more often; herbalists' beds lean less that way. Marsh herbs grow in the wettest biomes, as the climate has no marshes.
- **Fruit** is very rare in the wild (owner), a single plant about every 33 points (first guess). 35% of farms' crop fields are orchards, planted in rows by warmth alone. Some fruit grows only in orchards.
- **Vegetables:** each farm field of crops grows one crop suited to its biome, never a wild-only kind. In the wild, escaped crops are 1.5 times as common as wild fruit and wild-only plants are as common as herbs (owner).
- **Fungi** are mostly underground (owner): about 1 cave floor cell in 60. A cave is as warm as its land's yearly average. Each kind wants something to grow on or by, such as wood, dung, bones or water. Rarer kinds come up more often the deeper you go, and the rarest are a third as likely as rare ones above ground. Basements and cellars grow the wood, dung and soil kinds.
- **Fungi above ground** are a quarter as common as herbs, except lichens, which are as common as herbs in tundra and boreal forest. Where a tree was felled, wood-feeders may come up (40% of trees) until the sapling does.
- **Glowing fungi** give light when full grown, each kind its own colour. The light reaches the square root of the number of glowing cells joined together, and stops when they are picked.

Plants with a trunk (trees, palms, giant herbs, column cacti) block the way at every stage, so both sides agree whatever the clock says. Other plants never block.

## Growing and picking

- Herbs, vegetables and fungi have four stages. All four together take 2, 4, 8 or 16 world days, by kind. Picking sends the plant back: cut to stage 2, picked over to stage 3, coppiced to stage 1, or dug up and gone for a whole growth.
- Fruit plants are young, leafy, flowering, then fruiting (green, then ripe). They bear for 8 rounds before a young one takes over. Picking starts the round again from leaves.
- Everything is picked full grown or ripe, except some herbs, which give less a stage early.
- A herb or fungus gives 1 to 3; a large fungus always 1. Fruit and vegetables have a harvest tier, from always 1 up to 3 to 6.
- Skill adds the whole cube root of its percentage: Foraging to the most you can get, and the farming skill (Herbs, Orchards or Crops) to both the least and the most.
- Picking practises Foraging (herbs), Orchards (fruit), Crops (vegetables) or Mycology (fungi).

## Knowing herbs and fungi

Knowledge belongs to a character and only changes what is shown, never what a thing does (owner). An unknown herb is "Unknown herb" and its unknown effects are "?". Picking teaches a herb's name, eating it raw its first effect, and Alchemy the rest one at a time.

Fungi follow a stricter rule: **the game never gives wrong information** (owner). An unknown fungus is "Unknown mushroom", "Unknown lichen", or "Looks like X" when the player knows a lookalike X. Picking rolls a check to learn its name: 20% + Mycology + half of Foraging, at most 95% (first guess). Its effects and poison are shown only once its name is known. The wiki leaves out poisons and herb effects too: they are learnt by playing.

## Eating raw

Letting go of food on the clothes panel eats it. Food can also go on the action bar, except herbs, dishes and drinks. A bar slot stands for a kind of food, not one stack: it shows how many are carried, eats from the smallest stack, and is never automatic (owner).

- **Fruit** gives 1 Health a second for a quarter as many seconds as its kcal; the 25 exceptional ones last 1.5 times as long. Moving or being hurt ends the healing. Fruit harmful raw heals nothing.
- **Vegetables and fungi** heal a quarter of that, and only the ones people really eat raw.
- **Effects** on attributes, Health or Mana last as long as the full healing would and nothing ends them early, so harm from raw food is felt.
- **Herbs** give a weak dose of their first effect for 30 seconds, stronger with quality as far as Herbalism reaches. Herbs that bear fruit give the fruit's healing and effects as well (owner).
- Healing from food replaces earlier food. A herb's dose, food's healing and a poison run side by side.
- **Kind-only foods:** Bread (anyone), Dwarven Bread (dwarves only; others are refused) and Raw Meat (heals orcs and goblins, poisons others) are the owner's placeholders for food that depends on who eats it. They come only from the debug menu. Butchered meat can't be eaten raw by anyone yet. It is to take Raw Meat's rule, and the placeholder Raw Meat and Bread are to go (owner).

## Poisons

A fungus's poison is a real effect that runs beside food. Mild, moderate, severe and deadly ones last 30, 60, 90 and 120 seconds.

- **Onset:** at once, after 10 world minutes (10 real seconds), or after a world hour (a real minute). Poisons like the death cap's give 30 seconds of sickness, a world hour of false recovery, then the worst.
- **Hidden until recognised.** A delayed poison isn't shown unless the eater knows that fungus's poison or passes a Healing or Mycology check on eating it. It is learnt when it starts.
- **Deadly kills** (owner): it drains three times the eater's most Health over its time, half that on Easy, so only healing survives it. Every other poison stops at 1 Health.
- **Confusion:** fly agaric, panther cap and Dreamcap make one move in 8 stumble, by the same rule as drink. Psilocybin mushrooms are left out on purpose (owner): no recreational drugs. Poppies give only their seeds for the same reason.
- **Common ink cap** gives Toughness and Will +1 for 3 world days, but drinking alcohol in that time poisons at once.
- **Handling:** a few fungi harm whoever picks or grinds them. Anything worn on the hands stops touch; a bandana, litham, closed helmet or closed aventail stops spores.

## Milk, eggs, honey and flour

Milk (11 animals) and eggs (7) are one thing per kind of animal (owner), and honey comes from honeybees. Animals don't produce them yet, so herbalists sell them. Milk can be drunk and does nothing; honey can't.

Each of the 17 grains has its own flour (owner), as recipes ask for rye or wheat. One 30 g sheaf makes one sack, weighing the sheaf times the grain's yield: 95% for wheat and rye down to 65% for oats and rice. Flour never goes stale (owner). Millers sell flour of grains grown near the town, keep at most 10 sacks and make 2 or 3 a world day. Players can't have grain milled yet (below).

## Felling trees

Any tree can be felled. Holding a one-handed axe teaches Fell Tree and Cut Kindling; both need the axe held, not just carried.

- **Time:** 60 seconds untrained with a plain hatchet, down to 30 with Woodcutting and a fine axe. Any axe but a hatchet takes half as long again, whatever the skill (owner).
- **Blows** land every 2 seconds and add to the tree's own damage, so several fellers add up. Stopping loses only the blow under way, and the damage lasts a world day.
- **Logs:** 1 to 12 by kind and size, dropped where the feller stands; a quarter for a young tree, half for a half-grown one. A log is 30 × 30 × 100 cm of its wood, so oak weighs 63 kg. Its wood is green until it seasons: see [crafting](crafting.md).
- Banana, papaya and saguaro have no true wood and give 5 to 15 kindling instead (owner). A ripe fruit tree drops its fruit too, as if picked with no skill (owner).
- **Cut Kindling** splits a log into a 1 kg piece per whole kilogram in 20 to 16 seconds.

A felled tree is a stump for a day, then open ground, a sapling from day 5, and then a stage a week (young, half grown, grown), all in world days. A stump or young tree costs 1.5 times to walk over, a half-grown one 3 times. Only felled trees are saved: a wild tree's kind (27 of them) is rolled from its place each time, so changing the tree table changes standing woods, and a felled tree's entry is dropped once grown back.

## Fires to cook at

Carried kitchen tools work anywhere, and so do steps without heat. Places differ in the rest.

| Place | Oven | Tools it lends | Best quality |
| ----- | ---- | -------------- | ------------ |
| Lit hearth | Yes | Those on a Hearth or Range; a Stove has none | Any |
| Anywhere in a town | Yes | Every kitchen tool, Common | Any |
| Lit fireplace | No | None | Any |
| Lit campfire | No | None | Rare |
| No fire | No | None | Rare |

- **Campfires** are lit with Make Campfire, learnt on first carrying kindling; no tinderbox. A piece burns 5 to 10 real minutes by its wood's density, and a fire holds 5. Each piece leaves one Ash. Fires don't harm, block or spread (first guess).
- **Extinguish** puts a campfire or fireplace out in 2 seconds, giving back the kindling not yet caught (owner).
- **Hearths** are always lit where a household lives (towers, castles and forts); huts' and cottages' burn kindling. Anyone may use one, its tools and its storage (owner). A Range also has 8 storage places where dishes and resting food can lie.
- **Lit ones burn** whoever stands on them (owner): see [places](places.md).
- **Fireplaces** are a worse hearth (owner): a hearth's heat with nothing else.

## Cooking

Cooking names what it makes by **rules of cooking, not a list of recipes** (owner). The player lays kitchen tools in order and puts food in, and the panel shows what will come out. Up to two **rows** of steps run side by side, and a step can join them.

- **Tools:** Knife (any knife or dagger), Pan, Cauldron, Bowl, Oven, Sieve and Mortar, each with its own sub-skill. Pan, Cauldron and Oven need heat. Resting is time, not a tool.
- **Chance:** 100% + Cooking, halved for each step over the square root of Cooking (rounded up). A join counts as a step and a half. A failure uses everything up.
- **Ingredients:** every raw food (506 with salt and soy sauce) has culinary roles such as Starch, Protein or Aromatic, and says how it is cooked, its strength, and the most of a dish it should be. A new food needs its row; a test checks this.
- **Naming:** an output takes a real dish's name when it is close to one of 219. Otherwise it is named from its form and its two biggest foods, such as "Mutton and Turnip Stew". Seasoning in sensible amounts never changes a dish.
- **Fungi are always "Mushroom" in a generic dish's name**, so it never says which. A poisonous one carries its poison in, unless it is only poisonous raw and the dish is cooked. The preview doesn't warn of it.
- **Medicinal herbs** count as bitter seasoning: they give their effect but make the dish worse (owner).
- **Quality** is the ingredients' average, moved by balance (the roles the dish wants, less anything over its share), steps and sub-skills, and luck. Using one tool again on the same thing adds quality only once (owner).
- **Time:** 10 to 40 seconds a step by tool, a little less with skill.
- **Liquids:** bottles go in whole (100 ml); vessels and casks by the millilitre.
- **Meat goes by weight**, in recipes too, since cuts come in any size: a step takes so many grams of a piece and the rest stays with the cook.
- **What is drained off is gone:** water left behind by a step, but what dough and grain soak up, and the whey of strained milk aren't in what is made, so they make no servings.

### Eating dishes

A dish is counted in servings of about 300 g, its water counting only up to four times its food's weight. Eating one gives **Well Fed**: Health and Mana coming back a little at a time for 20 minutes at Poor and 10 more a quality step. Protein, fat and nuts lean it to Health, starch and sweet things to Mana, and the ingredients' own effects are added. Only the newest Well Fed counts, and moving or fighting doesn't end it.

Popups label food vegan, vegetarian, gluten free, lactose free or nut free, worked out from what went in. Oats count as gluten free, coconut is not a nut, chestnut and acorn are (owner).

### Food that rests

A row stopped early gives an intermediate: dough, noodles, roux, stock, butter, fresh cheese, warm milk and so on. It starts a later row, isn't eaten by itself, and keeps the history of what went into it. Its clock runs by **warmth** (owner): stopped at freezing, full pace at 20 °C, double at 40 °C. Carried food rests at 20 °C, food on the ground at the land's yearly temperature. The times below are first guesses.

- Dough is a step better from 1 to 4 hours' rest, and a step worse for each 8 hours after 12.
- Warm milk sets into yoghurt in 8 hours with a yoghurt culture, 16 wild.
- **Cultures** are strains of the Yeast item. A ferment always works without one, only slower and a step poorer (owner).
- Boiled, strained soybeans grow koji in 48 hours with a koji culture. Salted koji becomes moromi when wet or miso when not, and salted fresh cheese becomes cheese. These age a step better every 30, 20 and 15 game days, 3 steps at most. Press Oil turns moromi into soy sauce.
- **Resting, ageing and cultures raise the dish** made from an intermediate by one quality step at most, and spoiling lowers it by one (owner).

## Recipes

Recipe scrolls teach real dishes; every one of the 219 has one (owner). Scroll shops, inns and taverns sell them and quests may give them. Reading one puts it in the character's recipe book and uses it up; removing it from the book gives the scroll back.

- The book also remembers what the character cooked, generic dishes too, the latest first: 100 are kept, besides favourites, which are never dropped. Other crafts' recipes live in the same book, each counted apart so none pushes another out. Alchemy's formulas are written by the player ([crafting](crafting.md)).
- A real dish's recipe is **worked out from the dish table, not written by hand**. A test cooks every one and checks it comes out as its dish, so a new or changed dish row must stay distinct from its neighbours.
- **Water, milk and honey are enough from 95% of what is asked** (owner), as bottles go in whole: four bottles do for 410 ml. Foods stay exact.

## Casks, vessels and pouring

- **Casks** come in eight sizes: Pin 20 litres, Firkin 40, Kilderkin 80, Barrel 160, Hogshead 240, Puncheon 320, Butt 480 and Tun 960; and in five woods. Casks in the world have no owner: anyone may use them (owner).
- **Vessels** are the goblet, cup, drinking horn, tankard, flask, wine bottle, jug and waterskin, from 0.2 to 2 litres.
- **One Pour rule** covers casks, vessels and bottles: as much as fits, one liquid at a time. Potions and ink stay in their bottles. Juice and water mix into cordial, vinegar goes into a drink, and dyes blend. Drawing from a cask needs a Tap carried.
- **Sealed or opened:** a cask is sealed until something is poured in or out; after that only fermenting seals it again. A wine bottle or bottle filled from a cask starts sealed. A sealed drink never spoils (owner).
- Racks, cradles, bar counters and chests are furniture: see [places](places.md).

**Juice** is pressed from fruit with an oil press into a cask or vessel, about 0.7 litres a kilogram. Dry fruit, nuts and fruit harmful raw can't be pressed. **Cordial** is juice with up to as much water. A 250 ml serving of juice gives 1 Mana a second for 30 seconds; cordial, for 20 (owner). Water does nothing.

## Yeast

Each yeast keeps its own clock, even in a stack (owner). It is fed with a sack of flour and 100 ml of fresh water.

- **Under 12 hours** since its last feed, it splits into two alike. That uses it up until an on-time feed, so yeast can't be multiplied without end.
- **From 12 to 24 hours**, it gains progress by the feeder's Fermenting skill, which may raise it a quality step, up to Legendary (first-guess odds).
- **Each 24 hours unfed** costs it a step, down to Poor, which stays Poor until fed back up.
- One yeast starts one cask between feeds.
- Flour on a bottle of fresh water begins a Poor starter, ready in 24 hours. Taverns and inns, which brew, sell it (owner); shops' yeast is nearly always Common.
- Yoghurt cultures are never fed: a new one is meant to come from each yoghurt.

## Fermenting, ageing and vinegar

**Ferment** takes a cask holding juice, cordial, or fresh water with fruit or grain mashed in, and seals it until it is done. Grain makes ale, apples cider, pears perry, grapes wine and other fruit fruit wine. Grain ferments directly, without malting (owner).

- **Strength** is kcal a litre ÷ 68, up to what the best yeast stands: 7% for Poor, 9% for Common, 2 more a step, 20% for Artifact. Sugar left over makes it sweet. Under 1% nothing ferments.
- **Time**, in a Pin with one Common yeast: ale 24 game days, cider and perry 36, wines 90. Each size up adds 10%; better or more yeast is quicker.
- **Quality** is the yeasts' average, a step less for cordial or whole fruit, and another for a pine cask.
- **Ageing sealed** in oak raises it: 1 step for ale, cider and perry, 2 for fruit wine, 3 for wine. Pine spoils it, and other woods do little or nothing. A cask toasted in Woodwork ages faster.
- **In glass**, a sealed bottle ages at half oak's pace, to one step less than oak. Bottles age anywhere (owner). Nothing in an open tankard ages or turns: it keeps no clock.
- **Vinegar:** an opened cask's drink turns in 6 game days plus a quarter of its strength squared: 12 at 5%, 42 at 12%, never from 20%. Only a cask's drink turns: one poured into a jug keeps, which is accepted for now (owner), but how long it had been open goes with it when it is poured again (owner). Vinegar poured into a drink changes nothing up to a tenth of the mix. Past that the drink loses a quality step, and another for each further quarter; from half, or below Poor, it is all vinegar (owner).
- Opened juice doesn't spoil: after 2 game days it ferments wild into a Poor drink (owner).

The owner set the division by 68, the vinegar rule's shape and roughly these times. The other numbers are first guesses.

## Drinking alcohol

A fermented drink gives twice juice's Mana, plus units (10 ml of pure alcohol each). Units wear off at 1 every 10 real minutes for a 70 kg body (owner), faster for heavier ones. The thresholds grow with body mass and up to double with the Tolerance skill. The thresholds and penalties are first guesses.

| Stage | Units | What it does |
| ----- | ----- | ------------ |
| Tipsy | 3 | A third slower |
| Drunk | 7 | Two thirds slower, Intellect, Perception and Will −20%, one move in 10 stumbles |
| Very drunk | 12 | As drunk, but −40%, Agility −20%, one in 5; a minute's collapse on getting there |
| Poisoned | 20 | As very drunk, losing 1 Health a second, never the last point; collapse too |
| Hangover | | After being drunk, until 30 minutes after the last unit: the same three −10% |

The slowing stacks in full with a heavy load (owner). A stumble turns a move aside by a hash of the character and move number, so the client predicts it and a cheating client can't skip it. The stage is one timed effect like any other, and a collapse is energy spent, so neither needed rules of its own.

## Cellars

Castles (80%), stone towers (50%) and wooden towers (40%) may have one room of 3 to 8 large casks, in the basement, or on the ground floor where there is none, as in every castle and tower today. They hold ale, fruit drinks up to 120 game days old, vinegar or nothing. They are ordinary casks for anyone to tap or carry off. All numbers are first guesses.

## Decided, not built

- **Milling as trade** (owner): a miller buys a sheaf for 1 copper, mills it in about a minute (30 to 90 seconds by the miller's skill), one at a time in order, and offers the sack for 2 copper to anyone, not only whoever brought it. Sheaves brought in don't count towards his own 10 sacks. Paid trade, which it needs, exists.
- **Animals giving** milk, eggs and honey: see [mobs](mobs.md).
- **Bakers** selling yeast beside taverns and inns, farm shops selling eggs and milk, and taverns selling dishes. Until then herbalists fill in.
- **Learning Cook and Ferment.** Everyone has them from the start "for now".
- **Warmth for yeast and casks' clocks**, as cooking's have.
- **Taking a culture** from yoghurt or koji: the rule exists but no action uses it. Also rice koji.
- **Dishes** on the action bar, food on the ground drawn as itself, and a hearth's storage in the Cooking panel.
- **Recipes needing far less than a bottle** (Boiled Egg wants 10 ml) can't be cooked from bottles. Part of a bottle is to be used (owner).
- **Writing and copying recipe scrolls**, and Alchemy scrolls.
- **Herbs:** drying, seeds and planting (which will practise the Herbs skill, as nothing does now), harm from handling, buying one teaching its name, and Herbalism practice, books and teachers teaching effects.
- **Dye plants** such as indigo and safflower growing instead of only being bought. Marshes for marsh plants.
- **Fungus poisons from old food or eating one too often:** in the table, but nothing brings them on.
- **Magical fuel** that burns without being used up. A forge or lava as cooking heat that may burn food.
- **Moving big casks:** they exist only as very heavy items; the owner has not settled how they are moved.

## Where to look

- Plants: [herb](../shared/herb.md), [fruit](../shared/fruit.md), [vegetable](../shared/vegetable.md), [fungus](../shared/fungus.md), [wilderness](../shared/wilderness.md), and their models in [client: plants](../client/plants.md).
- Goods: [farmyard](../shared/farmyard.md), [flour](../shared/flour.md), [produce](../shared/produce.md), [durability](../shared/durability.md).
- Trees and fires: [tree](../shared/tree.md), [woodcutting](../shared/woodcutting.md), [campfire](../shared/campfire.md), [fireplace](../shared/fireplace.md), [crafting_bench](../shared/crafting_bench.md) (hearths).
- Cooking: [cooking](../shared/cooking.md), [food](../shared/food.md), [recipe](../shared/recipe.md), [client: cooking](../client/cooking.md).
- Drinks: [cask](../shared/cask.md), [vessel](../shared/vessel.md), [pour](../shared/pour.md), [juice](../shared/juice.md), [yeast](../shared/yeast.md), [fermentation](../shared/fermentation.md), [ferment](../shared/ferment.md), [alcohol](../shared/alcohol.md), [cellar](../shared/cellar.md), [cask_rack](../shared/cask_rack.md), [bottle_rack](../shared/bottle_rack.md), [bar](../shared/bar.md).
- Research, with every species and the owner's choices on them: [herbs](../research-herbs.md), [fruit](../research-fruit.md), [vegetables](../research-vegetables.md), [fungi](../research-fungi.md), [trees](../research-trees.md), [cooking](../research-cooking.md), [drinks](../research-drinks.md).
- Players' pages: [herbs](../../herbs/index.md), [fruit](../../fruit/index.md), [vegetables](../../vegetables/index.md), [fungi](../../fungi/index.md), [woodcutting](../../woodcutting.md), [casks](../../casks.md), [vessels](../../vessels.md), [yeast](../../yeast.md), [drinks](../../drinks.md). There is no page on cooking.
