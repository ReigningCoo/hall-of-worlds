# Items

What an item is, how it is carried, worn, valued, traded and worn out. See also: weapons, shields and what armour does to a blow in [combat](combat.md), making things in [crafting](crafting.md), food and raw goods in [food-gathering](food-gathering.md), attributes and skills in [characters](characters.md), hirelings' gear in [social](social.md).

## Principles

- **Only the server makes items and their ids** (owner). An id is a version 6 UUID that says nothing about the host, and stays with the item for good. Ids are never derived from other ids or chosen by a client. A client draws a new stack under a stand-in id until the server answers.
- **What an item is like is rolled once, on the server, and saved as its form.** It is not worked out again from a seed, because materials affect value: changing a roll table must not change items people own. Quality bonuses, sets' contents and value are the exception: they are worked out each time, so changing those tables does change existing items.
- **Rolls are ordered choices.** Quality comes first. Each choice sees those before it, and better quality leans towards finer materials.
- **"Must be" options go through one request**, from crafting drafts and the debug menu alike. What can't be made is refused by naming the option, never made broken.
- **Pictures are drawn once in 3D and kept in memory by what they show**, not by item. A disk cache was measured and dropped ([optimisations](../optimisations.md)).

## Categories and sizes

Every kind belongs to one of nine categories: Weapons, Armour, Clothing, Jewellery, Containers, Food, Valuables, Materials, Other (owner).

Wearables, gems and weapons come in six sizes, Tiny to Giant. Everything else is Medium, so a giant's coin is an ordinary coin (owner). Each side of an item's shape is multiplied by its size (0.25, 0.75, 1, 1.5, 2.25, 3), rounding down when enlarging and up when reducing, to at most 8 cells. Only the name shows size, not the picture ("Giant Sword"). Weapons and shields weigh by the cube of size; armour, clothes and footwear by the square (owner).

A weapon scaled to another size keeps only its generic name. A named weapon at an odd size ("Tiny Katana") comes only from asking for exactly that.

## Inventories and bags

**The grid.** Items have a weight and a shape and lie in grids, turned by quarter turns. A player's own grid is 8 wide with `max(32, Strength ÷ 4)` cells, Strength counted with every bonus (owner), so the last row may be short. Mobs keep a fixed grid by kind. A change the player makes is refused while it would cut away cells in use; a loss nobody chose, such as an effect running out, moves things to free room and drops the rest.

**Bags in bags.** A bag holds more inside than its outside suggests, as a plain grid would hold unbelievably few rings. The limits (owner): only a shape with fewer cells than the bag's outside, and fitting within it, goes in; at most 3 grids deep; and each bag has a most weight in all and often for each thing. So a Pouch is 2 × 2 outside and 4 × 4 inside, holding 1.5 kg and 500 g a thing; a Backpack is 3 × 4 and 10 × 12, for 25 kg. A grid can also belong to one item rather than its kind, as a shield's hollow for darts does.

**The belt** (owner). A worn belt gives bag slots: 1 at Poor and Common, one more a quality step, 6 at Artifact.

- An empty Pouch or Bag tied to a slot adds its cells to the end of the own grid, and its own limits stop applying. It comes off only once as many cells as it adds are empty at the grid's end.
- A *holder* (Keyring, Herb Pouch) keeps its own endless grid, takes only its kind of thing, is tied and untied with its contents, and makes them weigh less by its quality (nothing off at Poor, all of it at Artifact). One of each kind at a time. New things of its kind go there first. Herbs decay more slowly in a Herb Pouch: 2 times at Poor, doubled for each quality step (4 at Common, 64 at Legendary), and doubled again when kept cool, which nothing does yet (owner). Everything else tied to the belt decays as in the pack.
- A sheath, scabbard or frog hangs in one of two places any belt has, never a bag slot, and holds one weapon of a fitting kind, length and size. Drawing from it takes half the usual time.

A belt can't come off, or be swapped for a worse one, while the slots left couldn't take what is tied.

**The Way Inn's own things** are marked, stay in the inn when their holder leaves, and can't be sold or traded: see [way-inn.md](way-inn.md).

**Moving things.** Rearranging or sorting one grid is free. Moving to another container costs a little by weight, and a quarter of a second for a bag. Sort lays out largest first, or changes nothing if anything wouldn't fit. A filter fades what isn't in the chosen category; a bag fades by its own category, not by what is in it (owner).

**The bin** keeps the last thing dropped on it until the next destroys it, instead of asking for confirmation. **Locked items** can't be sold, traded or offered, and locked coins are never spent (owner).

**On the ground** things lie in bags anywhere on a level, never on the world map, shared by everyone there and kept until taken. From afar only how full a bag looks shows. Characters remember how bags looked, so a remembered one may be gone.

## Stacks

Items that look the same *as far as the player knows* share one place (owner). Bags never stack.

- **Separate items** each keep their own id. The stack goes by its bottom item's id, and things come off the top, last in first out, so a hidden cursed one turns up in its turn. A mixed stack shows a red "!".
- **Counted kinds** (coins, herbs, fruit, rivets and the like) are one item with a number. Splitting one makes a new id.
- **Stock** for crafts (ingots, cloth, planks) joins into one piece, the grams added.

Limits are server settings: 2,000 g a cell of the shape, and 99 in all. One item alone is always allowed.

## Coins

Copper (1 g), silver (3 g) and gold (5 g) coins are items with weight, 100 of one worth one of the next (owner). A stack reaching 100 turns into one of the next kind in the same container; gold stops at the stack limit. Locked coins turn into locked ones (owner), in stacks of their own. Mobs' money and quest rewards come as the fewest coins.

## Quality and bonuses

Qualities are Poor (grey), Common (white), Uncommon (green), Rare (blue), Epic (purple), Legendary (orange) and Artifact (gold). A plain roll gives 25%, 50%, 17%, 6%, 1.5%, 0.45% and 0.05% (first guess). Some kinds have none. Artifacts are always named and never made in shops.

**Quality bonuses** (owner). Weapons, armour, clothes and jewellery, never bags or tools, get one bonus for each step above Common. Each is to a different stat suiting where the item is worn: +5% to an attribute, speed, Defence, blow harm or resistance to magic, 5% less harm taken, +20 most Health or Mana, +0.2 a second restored, +1 cell of Darkvision or light, or one percentage point of a skill the item suits (a sword never helps axes). All sizes are first guesses. One bonus in 20 is a penalty, only on items with two or more, and another is doubled for it (first guess). Artifacts and set items never have penalties and give twice as much.

**Armour** also gives, for each kilogram of its own weight, +10 Toughness × quality (0.75 at Poor, 2 at Legendary, 2.5 at Artifact), −2 Agility and −1 most Mana (owner).

**Totals** are always rebuilt from scratch and rounded once, so no rounding builds up. When the most Health or Mana changes, the *share* stays (50 of 100 becomes 60 of 120), so changing clothes never heals.

**Requirements** (owner) make an item work less well rather than refusing it. Armour asks Strength (plates, scales), Agility (padding, leather, mail), or both when heavy, by its weight for the area covered. So every piece of a suit asks the same. Good bonuses and protection go from nothing at half the requirement to all at the requirement; penalties count in full. Other worn items don't count towards it, so nothing loops. Bows ask Strength by draw, shields by weight.

## Sets

A set item can be of Common to Legendary quality and is marked by a sliding metal edge, not a colour. Sets are a fixed pool of 1,024 (first guess), each rolled from its number alone, so every server has the same ones.

- A set has 2 to 7 pieces of one quality and one theme: all on one layer at different places, or all at one place on different layers. Any set may also have a weapon or two (owner).
- Any wearable can be a piece except whole suits, horses' armour, bags and the lantern.
- Wearing different pieces gives one bonus at each count from 2 up, and one more for the whole set, so five of five gives five. They are twice a quality bonus's size (first guess) and ignore requirements.
- A set item has one quality bonus fewer of its own, never fewer than one.

Set items never turn up in rolls or shops and can't be made (owner). One comes from a planet's last quests, once for each character ([quests](quests.md)).

## Secret magic, blessings and curses

Only worn things have these. Each is 5% likely on shop stock and mobs' gear (first guess). An item is blessed, cursed or neither, and either can go with magical (owner).

- **Magical** (Uncommon or better) fits perfectly up to one size away at Uncommon, one more for each step, whatever the fingers.
- **Blessed** can be taken off only by its wearer. **Cursed** can't be taken off by anyone; a spell that lifts curses clears it.

The server doesn't send a secret at all. It comes out when it shows: a curse when taking the item off fails, magic when it fits someone it otherwise wouldn't, or anything by the Identify spell. Found out is for everyone from then on. Dying isn't "taking off", so a killed mob still drops what it wore.

## Wearing things

A garment has one layer and a list of places, and fits a body only if it has every place and takes that layer. One thing goes on each layer of a place, except rings (one a finger), the back (a pack and a cloak) and hands.

| Layer | Holds |
| ----- | ----- |
| Skin | Underclothes, rings, necklaces, arming caps, linen coifs, skullcaps |
| Middle | Clothes, belts, footwear, padding, mail coifs, collars |
| Outer | Armour, cloaks, brimmed hats, packs, held things |
| Over | Surcoats, tabards, a horse's caparison, a slung shield |

- **A piece that only half covers a place doesn't count for it** (owner). A knee-length hauberk is not Legs, a long robe covers only Torso and Arms, and braies hang from the Waist, so hose go with them.
- A form can **leave places bare**: a sleeveless shirt the arms, fingerless gloves the fingers.
- **Lined armour also takes Middle**, so a lined cuirass won't go over a gambeson and an unlined one will. Half and full armour come with their padding.
- Fit goes by size and finger count; mittens fit any number. Talons, hooves and wings take no shoes, and closed helmets won't go over snouts, beaks or horns.

**Being covered never refuses a change, it only takes longer** (owner; refusing was more annoying than useful). Anything takes at least half a second. If something is over it, add 1 s and 4.5 s for each kilogram on top, counted once. Putting something on takes off whatever clashes, into the inventory. It is refused whole, with the reason, if any of that can't come off or has no room.

What dying drops goes by difficulty ([characters](characters.md)); on Hard, underclothes stay on.

## How garments and armour are generated

Armour, clothes, underclothes and footwear each have a form of properties and a grid of which values go together. Names, cells and weight come from the form.

**Names.** A piece takes the most specific name it earns, else a plain one, with an unusual material, weave or pattern first ("Striped Silk Robe"). Names are ones people know, checked with Google Books' Ngram Viewer. Clothes go up to about 1700, later ones rarer. Things of rank (floor-length tunics, gilt finishes) are Rare and better.

**Materials** are grouped by category, and fantasy ones sit in the ordinary categories: mithril is Metal, dragon scale Bone. Velvet, brocade and damask are weaves, and tartan a pattern of wool twill, not materials.

**Armour** has a *construction* (padded, mail, plate and so on, 13), a *style* (Gothic, Elven, Japanese and so on, 14), a material, and a finish or dye. A style narrows what may be rolled. One item covers both arms, legs, hands, feet or shoulders; an archer's bracer, a Classical manica and now and then a Classical greave cover one side but still take the whole place. A rigid torso piece may include its own mail shirt, and plates strapped over chausses are part of the chausses, rather than a fourth layer (owner).

**Suits** are single items made of their places' pieces, sharing style, material, quality and size: Armour Coat (torso, arms, waist), Corslet (neck, torso, waist), Half Armour (all but legs and feet) and Full Armour (all nine places). The torso is rolled first and the rest follow it. They are not "set items".

**Rings and necklaces.** Gems are whole items with their own quality, held in settings (owner), so [Jewellery](crafting.md) can set them and take them out, and the setting stays. A setting takes a gem of its size, smaller, or one size up, never an uncut one. Rolled rings are copper, silver, gold or iron; necklaces and crafted rings nearly any metal. One necklace at a time.

**Left out on purpose** (owner):

- Armour: single gauntlets, codpieces' shape, officers' crescent gorgets, European brigandine collars, kegelhelms, konos, Negau, enclosed and Brocas helms, Venetian helmets, pikemen's pots, kokyet, mahiole, and everything modern.
- Footwear: spurs, pattens, spats, crampons, platforms and the name "Wellington". Clothing: Jewish hats and liturgical names, and sensitive names (dastar, niqab, burqa, keffiyeh) for headwear ([clothing](../shared/clothing.md)). Nothing religious hangs from a necklace.
- "Sabatons", never "Sollerets"; "Hose", never "Chausses", as those are mail.

## Value

`value = (materials + labour) × quality`, worked out in shared code from the item alone (owner).

- Materials are the item's own weight × its main material's price a kilogram. Labour is the time to make it at Common with no bonuses, at half a copper a minute, paid in full however skilled the maker. The servings one cooking makes share its labour.
- Raw goods go by weight and abundance, without labour. The anchor: **a Common apple is 1 copper.**
- Quality doubles: Poor 1, Common 2, Uncommon 4, up to Legendary 32 and Artifact 64. No quality counts as Common. A bottle has a quality and price of its own, apart from what is in it (owner).
- The item's own part is × its condition. Contents, set gems and liquids add their own worth.
- Coins are worth their face; quest items and spoiled things nothing.

Values are kept in thousandths of a copper and rounded **up** only when shown or paid, so a stack's total isn't its shown "each" times its count. Every price but the anchor is a first guess.

## Shops' stock

Only the server works stock out, as the seed is secret. A shop aims for 5 to 30 things by its own quality, and catches up when someone opens it, from when the last thing was made. One thing is made at a time: a game hour for Common, a day for Rare, 30 days for Legendary, by the shop's quality and the kind (first guesses). Shops of a kind in one town each make and sell √n faster.

At its count, each new thing pushes one out, a Legendary half as likely to go as a Common. (Steeper curves filled shops with legendaries.) Nothing further back than 90 days is worked out. A shop left for a game day and below 80% of its count is topped up, so buying everything and coming straight back gets nothing. What players sell to it goes after 7 game days. Produce suits the climate.

## Trading

One trade window (T, or the Trade button at a shop's door) serves shops, people and players within 5 cells. **Nothing moves until the trade completes, and then all of it does** (owner). Closing the window or walking away forgets it, so nothing unpaid can be used or eaten.

**Shops** pay 50% of value and ask 150% (owner). Standing in the town and the Trading skill each move both by up to 25 points, but a shop always keeps at least 5% each way, so never better than 95% and 105%, and haggling can't go past those either (owner). Things the shop doesn't normally sell fetch half as much, each thing in a bag by its own kind.

- What is bought lies in the Buying box (8 wide, growing) while still the shop's; what is sold stays in the inventory, marked with a small bag.
- Coins are paid highest first and change given, whatever the weight. Only unlocked ones are spent, here and for wages, hiring, rooms and shares owed, and only they count towards what can be afforded (owner). What doesn't fit goes to the receive box, so a full pack never blocks a trade.
- What a shop pays is rounded **down**, or a pinch of anything would sell for a whole copper again and again.
- Coins, quest items, locked items and anything holding them can't be sold.

**Players and people** each have an 8 × 8 side, where coins can be offered too. Each locks in with the Trade toggle, to the trade as last shown: any change to either side, or to anything in what is offered, unlocks both. What each gets lands in a **receive box**, which weighs nothing and blocks any new trade until emptied, so it can't be storage. The Trading setting is Allow, Ask (the default) or Never. Such trades work only on levels, not in the Hall or on the world map. NPCs who aren't unfriendly take anything and give nothing back.

**Beggars** are in every town. Coins given to one raise standing by a point for each 10 copper, at most 3 a town a day (first guess). The Way Inn's bar is in [way-inn](way-inn.md).

## Durability

Every item has a **condition**, a percentage kept in hundredths, and a **ceiling**, the most repair can bring back (owner). *Wear* comes from use, lowers only the condition and can be repaired. *Decay* comes from time, lowers both and is never undone. At 0% a worn thing does nothing but can always be repaired. Nothing decays while it is still improving (ageing, seasoning).

**Effectiveness** is `1 − (1 − c)²`, so players needn't keep everything topped up: 75% condition works at 94%, 50% at 75%, 25% at 44% and 10% at 19%. Colours follow it, and it scales weapons' harm, protection, and good bonuses. Tools count a quality step worse below 75%, 50% and 25% effectiveness, and a broken one can't be used. Counted stacks and stock join at the weighted average; single items in different condition don't stack.

**Wear when two things meet** is `base × H_other × 100 × 100 ÷ (H_mine² × T_mine)`. H is hardness (steel 100, adamantine 200, mithril 150, iron 80, bronze 70, leather 30, wood 25, cloth and flesh 10); T is toughness by quality (Common 100, 15 more a step, Poor 85). The softer side takes most of it: an adamantine sword on steel armour wears at ¼ and the armour at 2 times. A weapon keeps the remainder of each blow's wear until it comes to a hundredth of a percent, so steel better than Common wears on creatures without armour too, only slowly (owner). Mithril and adamantine never do.

The amounts are first guesses. A blow costs a weapon 0.1%; armour loses 0.2% for each Health it takes off, more to flanges and beaks; a shield 0.1% for each Health kept off. Tools lose 0.1% a use. Footwear wears by the ground (rough cave floors most, grass least), clothes and bags by playtime, about 200 hours. A worn bag slows moves in and out, up to 4 times. Natural weapons never wear, nor does mobs' gear in use, so what a mob drops is given a condition of 90 to 100% (owner).

**Decay** runs on playtime while carried and real time while lying. What rots is paced by warmth and stops below freezing. Lifetimes at Common (first guesses): hides 7 hours; other animal parts a day; meat 2 days; dishes 3; fruit, vegetables and fungi 7; herbs 14; eggs 21; ointments and pastes 30; potions 60. Salted, dried and finished aged foods last ten times as long, and a salted hide stops until tanned. At 0% things become Rotten Food, Waste or a Spoiled Potion. A counted stack spoils whole; a rotten piece among separate ones comes off alone. Stale food does less, though poisons keep their strength. Materials lose quality steps at the same figures, but of *condition*. Opened drinks turn to vinegar by [their own rule](food-gathering.md).

**Repair** is one ability, whose panel lists everything carried, on the bench faced or lying in reach that can be mended. Blades are sharpened, other metal peened, mail mended, cloth and leather stitched, wood carved, each needing its own tool and a little material, and crafting tools are simply cleaned in 4 seconds ([table](../../durability.md)).

Half of what is missing comes back at no skill and all of it at 100% in the matching sub-skill, over 5 to 30 s (first guess), never past the ceiling and never lowering it.

## Items in text

An item in text is written `${item:<uuid>}`, only its id (owner), and shows the real item as it is now. The server finds it only among what it has loaded, and never says where it is or what secrets it has. Chat keeps its items as they were when sent.

## Decided, not built

- **Improving items:** resources and time raise quality a step at a time, each harder. Legendary to Artifact is a questline on one item: many hours, other planets, exact actions at exact times, and a mistake restarts it.
- **Commissions:** a shop makes a chosen kind of item at a higher price.
- **Gem sockets in armour:** up to 3 on any piece or suit, shown on the item's frame, not its model.
- **Claws and knuckle spikes** on gauntlets adding unarmed damage, an archery bonus for bracers.
- **Offering more or less than is due** in the trade window. The server already takes it: up to 5% short at full Trading skill, a fixed rule without dice; a tip up to 5% practises Trading, a bigger one unpractises it, and each 1,000 copper tipped is a point of standing (first guess).
- **A coin pouch and moneylenders.**
- **A real starting amount** in place of the 1 gold new characters get for testing. The amount is to be settled when prices are balanced (owner).
- **Containers scaled by size.** Only a bag's outside changes now, so a tiny pouch holds nothing. Minimum sizes, and how grids and limits scale, are not settled.
- **Bandoliers** for kinds that can't wear a belt: in the belt's place, with bag slots the same way.
- **An index of every item**, so text can find items the server hasn't loaded.
- **Garments over garments** (gowns, houppelandes, jerkins over doublets, haori).
- **Stealing and disarming**, with rules of their own for blessed and cursed things.
- **Speaking to, and perhaps trading with, any NPC.** Not settled.
- **Durability leftovers:** ammunition's one-off damaged flag could become condition; things in chests, wardrobes and on racks never decay; clothes give no warmth; moves from the ground or into belt-tied bags pay no bag time. Whether 50% condition should work at about 80% is not settled.
- **Real names** for sets and artifacts.

## Where to look

- Rules: [item](../shared/item.md), [bonus](../shared/bonus.md), [item_set](../shared/item_set.md), [requirement](../shared/requirement.md), [creature](../shared/creature.md) (wearing), [energy](../shared/energy.md), [ground](../shared/ground.md), [sheath](../shared/sheath.md), [item_text](../shared/item_text.md).
- Garments: [armour](../shared/armour.md), [clothing](../shared/clothing.md), [underclothes](../shared/underclothes.md), [footwear](../shared/footwear.md).
- Money and wear: [value](../shared/value.md), [trade](../shared/trade.md), [shop](../shared/shop.md), [produce](../shared/produce.md), [durability](../shared/durability.md).
- Client: [inventory](../client/inventory.md), [item_popup](../client/item_popup.md), [item_art](../client/item_art.md), [trade](../client/trade.md), [repair](../client/repair.md), [ground](../client/ground.md).
- Research: armour [arms](../research-armour-arms.md), [feet](../research-armour-feet.md), [hands](../research-armour-hands.md), [head](../research-armour-head.md), [legs](../research-armour-legs.md), [neck](../research-armour-neck.md), [shoulders](../research-armour-shoulders.md), [torso](../research-armour-torso.md), [waist](../research-armour-waist.md); [clothing](../research-clothing.md), [underclothing](../research-underclothing.md), [footwear](../research-footwear.md), [jewellery](../research-jewellery.md).
- Players' pages: [items](../../items.md), [durability](../../durability.md), [clothing](../../clothing.md), [underclothing](../../underclothing.md), [footwear](../../footwear.md), [jewellery](../../jewellery.md), [armour](../../armour/index.md), [controls](../../controls.md).
