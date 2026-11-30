# Research: manual ranged weapons

Handheld weapons shot or thrown by muscle alone (no gunpowder, no siege engines), their ammunition, what carries it, and the gear archers wear. Researched 2026-11-30 for the owner's review; nothing is built yet. When code follows, the code wins over this file.

## Method

Wikipedia's Projectile weapons, Bows, Crossbows, Throwing weapons (with throwing axes, spears and javelins, chain and rope weapons), Arrow types, Archery and History of archery categories (Archery wanders into sport by year: only its equipment pages were kept), plus a seed list of well-known names, gave about 120 titles. They were sorted by hand to 104 (firearms, siege engines, modern compound bows, sport and chain weapons held in the hand left out), ranked with the Google Books Ngram Viewer (`en-2019`, mean of 2000 to 2019) and read by Claude Opus through the API, quoting what it found in 31 fields. A script checked every quote against its article: 1,356 checked, 3 failed, 33 choices given without a quote (treated as hints). Gaps were filled from general sources found by web search (rates of shooting, sheaves, spanning, steel bows) and marked as such. Tools and data: `~/.claude/research-tools/ranged/`.

## Reading the tables

Sizes in cm, weights in g, draw weights in kgf (1 lbf = 0.4536 kgf), ranges in m. A plain number comes from a checked quote; `~` is an estimate; `=` is worked out from sourced numbers; `w` is from a web source, not Wikipedia. Popularity is uses per million words; `0` beside a capitalised name (Turkish bow, Mongol bow, English longbow) means Ngram couldn't count it in lower case, not that it is rare. `*` is inflated by other meanings (sling, quiver, harpoon, lasso, quarrel).

## Owner's decisions (2026-11-29)

- Handheld only. Siege engines and mounted engines are a separate later task (`todo-siege-engines`).
- Nets and bolas are in, catching rather than harming.
- Poisons are in now. Coating a weapon or ammunition uses enough poison to cover its harming part, within reason: a sheaf of arrows, one weapon, a handful of darts are each one coating.
- Arrows (and every projectile) are physical items. A miss flies on until it hits a wall or floor or runs out of momentum, then drops to the ground to be picked up. Hitting something hard (a wall, armour) gives a chance of breaking it: for now it becomes a "Broken arrow" (and the like); real item health later.
- Fire arrows are in, with little fire damage until there is more to burn (a thrown bottle of oil first, say).
- Ammunition stacks as its own items. A sheaf of arrows is 24 (the historical sheaf; 12 at first, changed 2026-11-30). Reloading from the inventory is much slower than from a quiver on the belt; a shot pouch on the belt does the same for sling stones, bullets and darts, so most ammunition has a quick way to reload.
- One Ranged Attack ability for every ranged weapon (as Attack is for melee), learned the first time a ranged weapon is wielded.
- Metal bows exist, far rarer than other bows, asking for much more Strength.

## Owner's answers to the review (2026-11-30)

- Slingshots (rubber bands) are out.
- No stringing action and no damp weakening composite bows: kept simple.
- Pila and angons that hit a shield fall out at once, lowering the shield bearer's Defence for about 5 seconds.
- Spanning tools (belt hook, goat's foot, windlass, cranequin) are their own items carried on the belt. They shorten reloading rather than being required, even for the heavy crossbows that historically could not be spanned without them: without one, spanning is just very slow.
- Returning boomerangs are caught again, and nets and harpoons come back on a line.
- Entangling as proposed: bolas trip or slow, nets hold until cut or struggled free, lassos hold while pulled.
- Kunai are out (a tool, not a thrown weapon).
- Skill tree: blowguns added under ranged; spear-throwers and entangling go under thrown (not strictly right historically, but fairer numbers).
- Arrows left in a body are recovered when butchering or looting it.
- Shields as holders are optional: only shields whose item data says so (five plumbatae in the hollow, say), and a shield that holds ammunition gives storage space shown in the middle of the inventory screen.
- Lead bullets are not recast for now (later, with smithing). A deformed bullet is like a broken arrow: it can still be shot, with much lower accuracy and damage. Broken arrows are read the same way: still usable, much worse.

## Families and what the game can vary

### Bows

What varies: construction (self, laminated, cable-backed, composite of horn, wood and sinew, metal), length, profile (straight, reflex, recurve, decurve, deflex; symmetric or asymmetric), limb section (round or D for longbows, flat and wide for flatbows), wood or core, nocks (horn), grip wrap, string (linen, hemp, silk, sinew, gut, rawhide), draw weight (from the bow's make and the Strength it asks), decoration. Draw (fingers or thumb) belongs to the archer, not the bow.

Rules the articles give:
- A self bow must be about the archer's height; its bending wood about 2.3 × the draw length. So self bows are long (about 150 to 210), composites short (about 100 to 140) for the same power.
- Composite glue fails in rain and humidity ("ruined by rain"; "glue weakens in monsoon"); laminated bows wrapped in birch bark or rawhide resist it; steel bows don't care and needn't be unstrung.
- Bows are kept unstrung; stringing a heavy recurve is hard and dangerous for the weak (Turkish archers strung them sitting, with straps). Shooting without an arrow ("dry fire") damages the limbs. Longbows weaken with use and were thrown away.

| Name | Popularity | Length | Draw weight | Arrow | Construction | What sets it apart |
| --- | --- | --- | --- | --- | --- | --- |
| Bow (generic) | 0.64 | ~100–200 | ~15–80 | 55–75 (modern) | any | |
| Short bow (generic) | 0.03 | ~100–140 | ~15–30 | ~60–70 | self | Weak, drawn to the chest |
| Longbow (generic) | 0.15 | 182 | ~35–80 | 61–83 | self | Narrow, round limbs, about the archer's height or more |
| English longbow | 0 | 187–211 (avg 198) | 45–84 | 61–83 (avg 76), 54–102 g | self, yew | Mary Rose bows; arrows in sheaves of 24 |
| Welsh bow | | ~180 | ~35–60 | ~75 | self, elm | Stiff, strong |
| Flatbow | 0.005 | 172–178 | ~15–40 | ~70 | self | Wide flat limbs, stiff handle |
| Holmegaard bow | | 170–180, under 6 wide | ~20–40 | ~75 | self, elm | Oldest kind; handle stiff, limbs bend to the tips |
| Composite bow (generic) | 0.02 | 115–140 | ~25–70 | 75–100 | composite | Short and powerful, hates damp |
| Recurve bow (generic) | 0.009 | ~110–170 | ~15–45 | ~70–85 | any | Tips curve away; noisier |
| Turkish bow | 0 | ~105–115 | 45 | ~65–70 (short with a siper) | composite | C-shaped unstrung, flight records 434 m |
| Mongol bow | 0 | ~130–160 | ~35–70 | 80–100 | composite | Range 536 m; warriors carried two |
| Manchu bow | | 196 | 68 (often) | ~90–100 | composite | Long ears with string bridges, heavy arrows |
| Gakgung | 0 | ~105–125 | over 20 | ~80 | composite | Small, highly reflexed; target 145 m, range 350 m |
| Yumi | 0.011 | 212–245 | ~10–30 | 85–110 | laminated, bamboo | Asymmetric, held a third up; effective 80 m, range 400 m |
| Steel bow | 0.008 | w88–108, w890 g | ~45–80 (game: very high) | ~70–80 | metal | Very rare; indifferent to damp; no need to unstring |

Cable-backed bows (Inuit: a cable of sinew twisted tight on the back of poor wood) and pellet bows (a pouch between two strings, shooting stones) could be variants later.

### Crossbows

What varies: prod (wood, composite, steel), draw weight, power stroke (European 10–18, Chinese about 51), stock wood, trigger (nut, lever, bronze box), spanning method, sights, bolts by length.

Spanning is the real choice: it sets draw weight and the time between shots, and the heavy methods need a tool.

| Spanning | Most draw weight | Shots a minute | Tool | Source |
| --- | --- | --- | --- | --- |
| By hand | ~35–70 | ~6 | none | estimate |
| Stirrup and belt hook (claw) | w90–160 | w~6 | hook on the belt | Todeschini's shooting |
| Goat's foot lever | w~70–110 | w~5 | lever, carried | Todeschini's shooting |
| Belt and pulley | w~150 | w~3 | pulley on the belt | Todeschini's shooting |
| Windlass | w270–340 | 2 | windlass, carried, put on each time | articles: arbalest 2 a minute |
| Cranequin | w~340–560 | 2 | rack and gear, carried | articles |
| Lever magazine (repeating) | low | 21–40 (7–10 in 15–20 s) | built in | Repeating crossbow |

| Name | Popularity | Draw weight | Range | Bolt | What sets it apart |
| --- | --- | --- | --- | --- | --- |
| Crossbow (generic) | 0.76 | 68–340 | effective 225, max 345 | 38–56, ~26–80 g | Carried spanned, a trigger; less training than a bow |
| Light crossbow (generic, hand-spanned) | | ~35–70 | ~100 | ~35 | |
| Heavy crossbow / Arbalest | 0.012 | ~150–340 | ~250 | ~45 | Steel prod, windlass, 2 a minute |
| Gastraphetes | 0.001 | ~50–80 | ~150 | ~50 | Belly-bow: spanned by leaning on a slider |
| Repeating crossbow (Chu-ko-nu) | 0.001 | ~10–20 | effective 70, max 180 | ~20–30 | Magazine of 7–10, little strength, poisoned bolts |
| Bullet crossbow | 0.002 | ~20–40 | ~50 | stone, clay or lead ball, 14 g | Blunt; quiet; for birds |
| Skåne lockbow | | 68–86 | effective 69 | ~40 | Simple: string in a groove, peg release |
| Austroasiatic crossbow | | ~20–40 | 20–30 | bamboo, poisoned | Hunting, bamboo prod, poison always |
| Slurbow | | ~60–100 | ~100 | ~35 | Bolt runs down a barrel |

### Slings

| Name | Popularity | Length | Ammunition | Range | What sets it apart |
| --- | --- | --- | --- | --- | --- |
| Sling | 2.14* | cords 61–100 (up to 220, 410 g) | stones, clay shot, lead bullets | max 400+ (record 477) | One hand, swung and let go; years of practice |
| Staff sling | 0.0005 | staff up to 200 | heavier stones, incendiaries | lobbed over walls | Two hands; the staff is a club too |
| Kestros | 0.0001 | thongs | a 53 cm dart with a 23 cm iron head | ~ | Short-lived: a dart hurled by a sling |

Slingshot (rubber bands, a modern invention) is left out (owner, 2026-11-30).

Sling ammunition: river stones (~40–150 g), clay shot (fired, can be heated to set thatch alight), lead "glandes" (almond-shaped 35 × 20 mm, 28 g, often moulded with symbols or insults; holed ones whistle). Lead deforms on hard targets and through armour harms by blunt trauma.

### Javelins and throwing spears

| Name | Popularity | Length | Weight | Range | What sets it apart |
| --- | --- | --- | --- | --- | --- |
| Javelin (generic) | 0.60 | 183–225 | ~700–1200 | effective ~15–20, max ~30 (80 with an amentum) | Weight at the front |
| Light javelin (generic) | | 100–110 | ~300–500 | ~20–30 | Verutum, djerid; carried several (velites 7) |
| Heavy javelin (generic) | | 200 | 1000–2500 | effective 15–20, max 33 | Pilum: soft iron shank bends, sticks in shields |
| Pilum | 0.065 | 200 | 1000–2500 | 15–33 | Two carried, thrown just before a charge |
| Angon | 0.001 | ~200, head up to 52 | ~ | 12–15 | Barbed; stepped on to drag a shield down |
| Spiculum | 0.007 | 190 | ~ | ~ | Later forms barbed |
| Soliferrum | 0 | 150–200, 1 thick | ~ | max 30 | All iron |
| Verutum | 0.0005 | 110, point 13 | ~ | ~ | Light |
| Djerid | 0.0003 | 100 | ~ | ~ | Carried several in a quiver, on horse or foot |
| Falarica | | 180 (head 90) | ~ | ~ | Incendiary: tow bound to the iron, sets shields alight |
| Harpoon | 0.48* | ~150–250 | ~ | ~ | Toggling head on a line: the catch is pulled in |
| Assegai | (blades) | already in `shared::blade` | | | Throwable |

### Darts and small thrown weapons

| Name | Popularity | Length | Weight | Range | What sets it apart |
| --- | --- | --- | --- | --- | --- |
| Throwing dart (generic) | 0.024 | 30–60 | ~ | max 70 | An arrow with a long head and short shaft |
| Plumbata | 0.001 | ~40–60 | ~200–300 | ~30–60 | Lead weight; five carried in the hollow of a shield |
| Shuriken | 0.048 | 12–21 | 35–150 | ~10 | Flat stars (hira) or spikes (bo); strung on a cord in the belt; poisoned or burning |
| Throwing knife | 0.062 | (blades) | | effective 50? | Already in `shared::blade` |
| Chakram | 0.007 | 12–30 across | 200–400 | effective 46, max 100 | Ring with an edge; up to 8 worn on the arm or turban |
| Throwing iron (Mambele, Kpinga) | 0.0007 | 56 | ~ | 9 | Several blades and a hook; 3–4 behind the shield |
| Swiss arrow | 0 | ~60–100 | ~ | 50 | Thrown with a knotted string |

Kunai are mainly a tool and stabbing point, not thrown: left out (owner, 2026-11-30; perhaps a tool later).

### Throwing axes and clubs

| Name | Popularity | Length | Weight | Range | What sets it apart |
| --- | --- | --- | --- | --- | --- |
| Throwing axe (generic) | 0.006 | ~40–60 | ~500–800 | ~10–15 | Turns once in flight so the edge strikes |
| Francisca | 0.003 | haft 40–45, head 14–15, edge 10 | 600 | 12 | Thrown in a volley; shatters shields |
| Tomahawk | 0.34* | under 61 | head 260–570 | ~10 | Light; melee too |
| Hurlbat | | ~ | ~ | ~ | Spiked, on a line pulled back |
| Throwing stick (generic) | 0.033 | 61–91 | ~300–600 | over 100 | Spins flat; a club too |
| Boomerang | 0.36 | span 25–30 | 70–110 | 3–60 | Returns to be caught; light, for birds |
| Kylie | 0.003 | ~60–100 | ~400 | ~100+ | Heavy, does not return |
| Knobkerrie | 0.010 | ~60–90 | ~500 | ~20 | A knobbed club, sometimes thrown |
| Rungu | 0.002 | ~45–60 | ~ | ~ | Thrown or swung |
| Waddy (Nulla nulla) | 0.001 | 100 | ~ | ~ | Hardwood; splits shields |
| Valari | | ~ | ~ | ~ | Curved iron or wood, at the neck to kill, the legs to stop |
| Cateia | | ~ | ~ | ~ | Curved club that may return to the skilled |

### Entangling

| Name | Popularity | Size | What it does |
| --- | --- | --- | --- |
| Bolas | 0.13 | 2–9 weights (usually 2 or 3) on cords | Wraps the legs; can break bones; one-weight `perdida` lost on purpose |
| Throwing net | 0.013 | 300 across, lead weights | Cast underhand; a drawrope on the wrist pulls it back or closes it; snags shields and weapons |
| Lasso | 0.43* | 850–2100 rope | A noose: tightened and held or tied off |
| Surujin | | 200–300 rope, weights both ends | Ensnares a weapon or limb, then pulled |

### Blowguns and spear-throwers

| Name | Popularity | Length | Ammunition | Range | What sets it apart |
| --- | --- | --- | --- | --- | --- |
| Blowgun | 0.13 | 120 (50 short) | darts 5–20, 0.8 g; clay pellets | 10–20 (curare darts at 30–40 paces) | Breath alone: quiet, weak, nearly always poisoned |
| Sumpitan | 0.002 | ~180–210 | darts | ~30 | Borneo; a spear blade lashed to the end (from general sources) |
| Spear-thrower (atlatl) | 0.062 | 50–88 | darts 120–270 | accurate to 20, record 260 | A lever: dart at 20–30 m/s; pierced mail and padding, not plate |
| Woomera | | 61–91 | spears | ~ | Also a bowl, a knife, a fire saw |
| Amentum | 0.002 | leather strap | javelins | 20 → 80 | A thong on the javelin: four times the range |

## Ammunition

| Name | Length | Weight | Use | Notes |
| --- | --- | --- | --- | --- |
| Arrow (generic) | 45–152 (war 61–83) | war 54–102 | bows | Wood shafts break often; enemies pick them up and shoot them back |
| Bodkin | head up to 11.5, 1 thick | | armour | Needle bodkins pierce mail and padding, bend on plate; plate-cutters shorter and hardened |
| Broadhead | head ~5–10, 2–4 blades | | flesh, game | Wide wounds, little against armour |
| Barbed / swallowtail | | | flesh | Hard to pull out |
| Trilobate | | | | Three-bladed, Scythian |
| Blunt (judo) | | | small game | Doesn't stick in trees, easy to find |
| Fire arrow | | | setting alight | Tow and pitch bound behind the head (malleolus); little harm |
| Whistling arrow (kabura-ya) | | | signal | Whistles: alarms, messages tied on |
| Flu-flu | | | birds | Heavy fletching stops it in about 30 m: easily recovered |
| Short arrow (pyeonjeon) | ~40 | | range | Needs an overdraw guide; enemies can't shoot it back |
| Crossbow bolt (quarrel) | 38–56 | 26 (modern) to ~60–80 (medieval, ~) | crossbows | Shorter and heavier; square heads |
| Javelin, dart, axe | as above | | | The weapon is its own ammunition |
| Sling stone, clay shot, lead bullet | 3.5 (lead) | 28 lead, ~40–150 stone | slings | Lead deforms; stones lost |
| Blowgun dart, clay pellet | 5–20 | 0.8 | blowguns | Darts with a cotton or kapok wad (general sources) |

Wood shafts: ash, poplar, beech, hazel, birch, cedar; bamboo and reed. Fletching from three matched half-feathers (one wing's for one hand), goose, swan, eagle, crane.

## Carrying and reloading

| Holder | Holds | Worn | Notes |
| --- | --- | --- | --- |
| Quiver (belt or hip) | w24 (one sheaf), ~12–30 | belt | Arrows drawn by the nock; the quick one |
| Back quiver | ~20–40 | back, strapped | Drawn over the shoulder |
| Gorytos | bow and ~30 arrows | left hip | Scythian: bow case and quiver in one |
| Yebira / yazutsu | ~ | back or hip | Japanese, open frames or closed tubes |
| Arrow bag | 24+ | carried | Drawstring keeps rain off; slow |
| Pyeonjeon quiver | 20 arrows + 10 short | | |
| Bolt case | ~20–50 (Wei: 50) | belt | (Estimate for European ones) |
| Javelin quiver | ~3–7 | back or saddle | Djerid; velites carried 7 |
| Shot pouch / net bag | ~20–30 stones, more lead | belt | Stones in a woven net bag, bullets in a pouch |
| Shield hollow | 5 plumbatae, 3–4 throwing irons | shield | Darts carried in the shield itself |
| Cord or dowel in the belt | ~9 shuriken | belt | |
| Arm or turban stack | up to 8 chakrams | arm, head | |
| In the bow hand | a few arrows | hand | Hadza and horse archers: fastest of all, few |

Rates of shooting: longbow about 10–12 arrows a minute in short bursts (the articles: "twelve or more"), w5–6 sustained; crossbow 2 a minute (windlass), w~5–6 with a belt hook or goat's foot; repeating crossbow 7–10 in 15–20 s, then a reload of the magazine. A sheaf of 24 lasted a longbowman 2 to 5 minutes. Nothing measured reloading from a pack: the owner's rule makes it much slower.

## Gear worn

| Name | Worn | Material | Does |
| --- | --- | --- | --- |
| Bracer | bow arm's forearm | leather, horn, bone, stone; silver | Keeps the string off the arm and catches loose sleeves |
| Stone wrist-guard | forearm, by cords | slate, greenstone, gold rivets | Bronze Age; a status piece, maybe a whetstone |
| Thumb ring | drawing thumb | horn, bone, antler, jade, metal, leather | Thumb draw (Turkish, Mongol, Manchu, Korean bows) |
| Finger tab | drawing hand | leather | Finger draw |
| Shooting glove (yugake) | drawing hand | deerskin | Japanese and European |
| Bowstring (spare) | in a pouch | linen, hemp, silk, sinew, gut | Strings wear out; archers carried spares |
| Archer's stake | planted | wood, iron-bound | 183 long, against horses (for later) |

## Against armour and after the shot

- Arrows: bodkins pierce mail and gambeson, barely or not at all plate (a 2019 test failed against a 15th-century breastplate); broadheads do little against armour. A heavy war arrow at 220 m still hurts.
- Crossbow bolts pierced shields and iron corselets.
- Slings: through armour by blunt trauma, not piercing; lead better than stone.
- Javelins: pila and angons stick in shields and drag them down; francisca shatters shields; waddy splits them.
- Spear-thrower darts pierced mail, leather and cotton, not plate.
- After the shot: wood shafts break often; needle bodkins bend on plate; pilum shanks bend so they can't be thrown back; lead bullets deform; shuriken are expendable; blunt and flu-flu arrows are made to be found; broken arrows were recut into short arrows; harpoons, hurlbats and nets come back on a line; boomerangs return.

## Poisons

From the articles (for the coating rule, not doses): curare (paralyses; boiled to a paste, stored in bamboo tubes, pots or gourds; meat stays safe to eat), aconite (Ainu `surku`, the Chinese "tiger-killing poison" on repeating crossbow bolts), Strophanthus and oleander (heart), Antiaris (upas) sap, Diamphidia beetle larvae (slow: victims live 4–5 days), poison frog skin, snake venom. Applied by smearing, dipping, rubbing or soaking. Blowgun darts, Austroasiatic crossbow bolts and arambai darts are nearly always poisoned; shuriken sometimes.

## What the sources didn't say, and what to do

| Gap | Decision proposed |
| --- | --- |
| Weight of most bows, crossbows, javelins | Work out from material and size, as blades do |
| Draw weights for most named bows | Estimates in the tables; game draw weight comes from make and the Strength asked |
| Spanning times | Web sources (one reenactor's shooting) and estimates; tune in play |
| Reload from quiver vs pack | Owner's rule; no source |
| Arrow breakage rates | None found: a chance by what is hit (wall, armour, flesh, ground), tuned in play |
| Poison doses | Not sought; the coating rule works by the coated part's size |
| Steel bow draw weights | No measured figure; owner's rule (much more Strength) |
| Bolt weights (medieval) | Estimate 60–80 g |
| Returning boomerangs, nets, bolas | Rules to design; no numbers needed |

## Questions for the owner

1. None open: all 12 were answered on 30 November 2026 (see "Owner's answers to the review").
