# Research: blunt and flexible weapons

Clubs, maces, war hammers and picks, flails and chain weapons, staves, short fighting sticks, whips, fist weapons and work tools used as weapons, with the blunt-headed polearms. Researched 2026-12-01 for the owner's review; nothing is built yet. When code follows, the code wins over this file.

## Method

Wikipedia's Blunt weapons, Clubs (weapon), Maces (bludgeons), Hammers, Stick and staff weapons, Whips, Stick-fighting, Polearms and Medieval polearms categories, with the Japanese ones (Clubs and truncheons, Samurai chain and police weapons, Weapons of Okinawa) and Weapons of India, gave about 570 titles. They were sorted by hand to 112 candidates in ten families, ranked with the Google Books Ngram Viewer (`en-2019`, mean of 2000 to 2019) and cut to 85, which Claude Opus read through the API, quoting what it found in 30 fields. A script checked every quote against its article: 1,330 checked, none failed, 10 choices given without a quote (treated as hints). Head sizes and weights are rarely in the articles, so museum records found by web search fill the European maces, hammers and flails (marked `w`), and the rest is estimated or worked out from wood and iron densities. Tools and data: `~/.claude/research-tools/blunt/`.

## Reading the tables

Sizes in cm, weights in g. A plain number comes from a checked quote; `~` is an estimate; `=` is worked out from sourced numbers; `w` is from a museum record or other web source, not Wikipedia. Popularity is uses per million words; `*` is inflated by other meanings (club, staff, hammer, maul, flail, whip, scourge, sai, crop); `0` beside a name with a macron or apostrophe (ōtsuchi, cat o' nine tails) means Ngram couldn't count it, not that it is rare. Names cut from each family are listed under it.

## Owner's decisions (2026-11-30)

- Every group is in: clubs, maces, hammers, flails, staves, whips and chain weapons, blunt polearms, martial-arts sticks, tools used as weapons, knuckledusters and saps.

## Owner's answers to the review (2026-12-01)

- **Blade or blunt:** a weapon whose split has more than 10% cut goes in `shared::blade`; stabbing can stay with blunt, so spikes, points and beaks are fine on a blunt weapon. Whips are the exception: their cut comes from the lash, not a blade, so they stay their own family whatever their split. Moved to `blade`: the macuahuitl, the kusarigama, the gunstock war club's bladed forms, the sagaris's axe form and the vajra-mushti's war form; only fully blunt items (and whips) are in `shared::blunt`.
- **Blunt polearms** (Lucerne hammer, bec de corbin) are long rows of the Hammer family, on the Hammer skill. The poleaxe stays a Polearm in `blade` (it has an axe blade).
- **Short sticks** (tonfa, jitte, sai, war fan, kubotan, yawara, baston, tanbō, tekkan) are a Stick family with its own skill. **Knuckledusters** use the Unarmed skill and add to the punch's harm; spiked ones add some stab.
- **Thrown clubs:** one item does both, swung with Attack and thrown with Ranged Attack (as `ranged::thrown_blade` does for blades). The knobkerrie, rungu, waddy and throwing club move from `shared::ranged` to `shared::blunt`, and saved throwing clubs load as the new clubs. Anything can be thrown in the end, but most things only as a distraction (later).
- **Whips** strike at range: the lash's length plus the wielder's reach, at most 3 m. They are often used indoors, and longer would need room round the user.
- **Chain and cord weapons** (meteor hammer, rope dart, kusari-fundo, surujin, slungshot) are in now, ensnaring with the ranged plan's Tangle.
- **Against plate:** flanged maces, split hammer faces and beaks should do better, by wearing armour down faster rather than by a flat bonus. That needs item durability and repair first (a TODO); until then they do nothing extra.
- **Flails over shields:** flails and three-section staves will get round part of a shield's block, with a slower recovery after each blow, once shields are items.
- **Punishment whips** (cat o' nine tails, knout, scourge) are in, for particular mobs and quests later.
- **Tools** (hammer, mallet, sledgehammer, pickaxe, splitting maul, crowbar, shovel, threshing flail) are weapons now, with a TODO for them to become real tools.
- **Hidden parts** (the makila's spike, the jitte's blade, the chigiriki's chain) are kept, and the weapons stay blunt as they appear blunt. A hidden part's damage type is 0 in the visible split, so it only comes up through aim: once the weapon skill is past a minimum, when aim lands on the weakest place and the hidden part's type gets more through that place's armour than any visible type, the hidden part is used. The first time against an enemy in a fight it is a critical; after that it is an ordinary choice against them. The item popup notes the hidden part.
- **Quiet weapons:** each weapon has a loudness for its blows (`shared::noise`): a cosh, blackjack, sap or slungshot near silent, wooden sticks and staves quiet, metal heads ordinary, and a whip's crack loud (it breaks the sound barrier).

## What the game already has

- The skill tree has empty Club, Mace, Hammer (War Hammer), Flail, Staff (Quarterstaff) and Whip branches under melee, and the same five under Defence (`skill/branches/combat.rs`, `defence.rs`).
- `shared::blade` already makes side heads with a hammer back (`Back::Hammer`) and beaks (`SidePart::Beak`): the poleaxe is a Polearm row there. `combat::Split` already gives a hammer back blunt and a beak stab.
- `shared::ranged` already has the throwing club, throwing stick, knobkerrie, rungu and waddy as thrown weapons (ranged plan PR 1).
- Armour already favours blunt against mail (mail stops 35% of its figure against blunt, plate 80%, padding 75%: `shared::protection`).

## Families and what the game can vary

### Clubs

A stick thickened, knobbed or weighted at the striking end, all one piece or nearly so. Ancient everywhere; the simplest weapon.

| Name | Popularity | Head | Overall | Weight | Hands | What sets it apart |
| --- | --- | --- | --- | --- | --- | --- |
| Club |  | thickened end | ~40–100 | ~500–1500 | One or two | Generic. Cudgel, bludgeon |
| War club* | 0.61 | knob or thickened | ~60–90 | ~700–1400 | One | Generic for a club made for war |
| Truncheon | 0.21 | none | 46–91 | ~400–900 | One | Straight stick, 3.2 thick, fluted grip; riot baton the longer |
| Shillelagh | 0.03 | knob from the root | 91–152 | 907 (loaded) | One | Blackthorn, soot-black, iron ferrules, wrist strap; a loaded stick has lead in the knob |
| Knobkerrie | 0.02 | spherical or oval knob | ~45–90 | ~500–900 | One | Also thrown (already a ranged item) |
| Patu | 0.02 | flat paddle | ~30–45 | ~500–1200 | One | Short flat club of wood, whalebone or stone (mere); wrist cord through a hole |
| Waddy | 0.01 | pointed or hooked head | 100 | ~800–1500 | One | Branch junction; could split a shield; also thrown |
| Kanabō | 0.001 | studded or spiked, polygonal | 140 | ~3000–8000 | Two | Iron-studded or all iron; tetsubō the one-handed form |
| Rungu | 0.002 | knob or ball | 45–50 | ~400–700 | One | Throwing club (already a ranged item) |
| Macuahuitl | 0.004 | flat paddle with obsidian edges | 91–122 | 2000–3000 | One or two | 6–8 blades a side: a club that cuts. **Moves to `blade`** (over 10% cut) |
| Gunstock war club | 0.0002 | gunstock crook | ~65–85 | 907–1361 | One | Spiked or plain forms here; **forms with blades move to `blade`**; brass tacks |

Cut: baseball bat and trench club (modern), mere and ula (merged into patu and the throwing club), totokia, leiomano (shark-tooth edged), bulibuli, ball-headed club (no article).

### Maces

A separate head, usually metal, on a haft of wood or metal: knobbed, flanged or spiked. The mace was the answer to mail and then plate.

| Name | Popularity | Head | Haft | Overall | Weight | Hands | What sets it apart |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Mace |  | knob, disc, pear or flanged, w~10–14 long | ~40–60 | w53–65 | w580–1600 | One | Generic. Bronze or iron head on wood, later all steel |
| Flanged mace | 0.006 | 6–8 flanges, w14 long | ~40–55 | w53–65 | w580–1600 | One | Flanges bite into plate; Met piece 53.5 cm, 850 g |
| Morning star | 0.002 | spiked ball or cylinder, top spike | ~50–200 | ~60–80 (one hand), 183–235 (two) | ~1200–3000 | One or two | Wood with nails and spikes, langets; often peasant-made; holy water sprinkler the English name |
| Gada | 0.026 | sphere with a top spike | ~50–90 | 67 (ceremonial) | ~2000–6000 | One or two | Indian; mudgar the wooden training form |
| Pernach (shestopyor) | 0.0 | six flanges like feathers | ~50–60 | ~60–70 | ~800–1400 | One | Eastern Europe; also a badge of rank |
| Bulawa | 0.0005 | solid round head | ~40–60 | ~50–70 | ~800–1500 | One | Polish and Cossack; mostly a sign of command |
| Goedendag | 0.0006 | staff widened at the end, spike by a tang | 90–150 | 90–150 | ~2000–3000 | Two | Staff 5–10 thick; spiked against horses, then clubbed |
| Plançon à picot | 0.0 | iron-shod shaft, top spike | 100–150 | 100–150 | ~2000–3000 | Two | Cheap; very good against armour |
| Aklys | 0.0 | small spiked club | ~30–45 | ~40–60 | ~400–800 | One | Thrown on a strap and pulled back (the article's 2 m is a Roman javelin, not this) |

Cut: mudgar (exercise club, a note under gada), mazzarella, Kanak war club, roundhead, assassin's mace.

### War hammers and picks

A head at the side, like an axe's: a hammer face (flat, crowned or split into 3–4 points so it doesn't slide), often a beak or spike behind and a spike on top. Short for riders, long for knights on foot.

| Name | Popularity | Head | Haft | Overall | Weight | Hands | What sets it apart |
| --- | --- | --- | --- | --- | --- | --- | --- |
| War hammer | 0.03 | face and beak, w21.6 long | 60–180 | w50–203 | w850–2610 | One or two | Generic. Met one-handed 50–57 cm, 1.0–1.1 kg; long Italian 203 cm, 2.6 kg |
| Horseman's pick | 0.0003 | long spike, slightly down-curved, small face | ~45–70 | w50–61 | w850–1100 | One | Nadziak; small wounds, rarely fatal at once; pulls riders down |
| Maul* | 0.17 | heavy hammer head of wood, lead or iron | ~80–150 | ~90–160 | ~2500–6000 | Two | Archers' lead mauls; a stake-driver turned weapon. Shares the war hammer article |
| Obuch | 0.0 | face and down-curled beak | 80–100 | ~90–110 | ~900–1400 | One | Polish; with the karabela sabre |
| Ōtsuchi | 0 | huge wooden block | 183 | 180 | ~4000–8000 | Two | Breaks gates rather than armour |
| Sagaris | 0.0008 | hammer face and ice-pick point | ~60–90 | ~70–100 | ~800–1500 | One or two | Scythian; klevets the shorter form. **The axe-edged form moves to `blade`** |
| Lucerne hammer | 0.0 | 4-pronged face, rear beak, long top spike | ~130–170 | 150 | ~2500–3500 | Two | Langets and side lugs; knightly foot combat |
| Bec de corbin | 0.0002 | stout beak, blunt face, short top spike | ~150–180 | ~170–200 | ~2500–3500 | Two | Raven's beak; bec de faucon the related falcon's beak |
| Poleaxe | 0.02 | axe or hammer with spike, fluke or hammer behind, top spike | 150–200 | 150–200 | ~2000–3000 | Two | Already in `blade` as a Polearm row; rondel, langets, butt spike |

Cut: martel de fer (no article; the French name for a horseman's hammer).

### Flails and chain weapons

A striking end joined to a handle by chain, rope, strap or hinge, or a weight on a cord or chain with no handle at all. Strikes round shields and parries, entangles weapons, recovers slowly after a blow or a miss. Historically uncommon in Europe, and many museum pieces are 19th-century fakes.

| Name | Popularity | Head | Handle | Chain or cord | Overall | Weight | Hands | What sets it apart |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Flail* | 0.44 | ball, spiked ball or bar | w20–70 | w~15–40 | w50–111 | w960–2440 | One or two | Generic. Met pieces 49.5 cm 964 g, 110.8 cm 2438 g |
| Military flail | 0.0003 | 1–3 balls or iron-shod bars | ~120–180 | ~30–60 | ~160–230 | ~2500–3500 | Two | Grown from the threshing flail; mangual the long-chained form |
| Kisten | 0.001 | weight, spiked or not | ~30–50 | ~15–30 leather or rope | ~50–80 | ~500–1000 | One | Eastern European, often for riders |
| Nunchaku | 0.03 | two equal sticks | 30 each | 7.6 | ~68 | ~400–600 | One (or a pair) | Octagonal for fighting; chain wraps a weapon to disarm |
| Two-section staff | 0.0002 | short rod | ~150–180 | ~10–20 | ~180–220 | ~1500–2500 | Two | The long flail: threshing flail's shape |
| Three-section staff | 0.0 | three equal staves | 60–70 each | 13 between | ~200 | ~1500–2500 | Two | Strikes over a shield; traps and chokes |
| Chigiriki | 0.0003 | iron weight, round or spiked | ~60–150 | ~60–180 | ~120–330 | ~1000–2000 | Two | Chain sometimes hidden in the staff |
| Meteor hammer | 0.002 | 1 or 2 balls, up to 3000 | none | 200–600 | 200–600 | ~1000–3500 | Two | Single-headed on 6 m, double on 2–3 m; ensnares |
| Kusari-fundo | 0.0005 | weight each end, 56–112 | none | 30–120 | 30–120 | ~200–500 | One or two | Police arresting weapon; manriki-gusari |
| Surujin | 0.0 | weight each end, or weight and spike | none | 200–300 | 200–300 | ~400–800 | Two | Rope; Okinawan |
| Rope dart | 0.0009 | blunt metal dart | none | 300–500 | 300–500 | ~200–400 | Two | Shot out and pulled back; a flag behind the dart |
| Slungshot | 0.005 | weight in a monkey's fist knot | none | ~50–100 (weapon) | ~50–100 | ~200–500 | One | Sailors'; silent |
| Kusarigama | 0.002 | sickle with chain and weight | ~40–60 | ~200–300 | ~250–350 | ~800–1300 | Two | **Moves to `blade`** (a sickle); its chain and weight entangle as here |

### Staves

A plain pole of hardwood, swung and thrust with both hands. Weights below are worked out from ash (0.67 g/cm³) at the sourced length and thickness.

| Name | Popularity | Overall | Thickness | Weight | Hands | What sets it apart |
| --- | --- | --- | --- | --- | --- | --- |
| Staff |  | ~120–270 | ~2.5–3.5 | ~600–2000 | Two | Generic |
| Quarterstaff | 0.03 | 180–270 | ~3 | =850–1300 | Two | Ash; sometimes iron-tipped or a spike at the ends; the long staff to 11–12 ft |
| Bō | 0.004 | 182–270 | 2–3 | =600–1100 | Two | Round, square, hexagonal or octagonal; tapering to the ends |
| Jō | 0.004 | 127 | ~2.4–3 | =400–600 | Two | Short staff; improvised from a branch |
| Gun | 0.0001 | 183 | ~2.5–3 | =600–900 | Two | Thick at the base, thin at the tip; wax wood |
| Lathi | 0.06 | 60–100+ | ~2.5 | ~300–600 | One or two | Bamboo, sometimes metal-pointed; crowd control |
| Makila | 0.0008 | 100–140 | ~2.5 | ~500–800 | One | Basque; knob pommel, ferrule, lanyard, a hidden spike under the top |
| Walking stick* | 6.0 | ~85–100 | ~2.5 | ~300–600 | One | Ferrule and knob or crook; may hide a blade; penang lawyer is lead-loaded |
| Hanbō | 0.0009 | 90 | 2.4–3 | =280–430 | One or two | Half a bō; also restrains and throws |
| Singlestick | 0.005 | 86 | 2.5 | =280 | One | Ash rod through a basket hilt: a practice sword |
| Naboot | 0.0007 | ~120–150 | ~3 | ~600–900 | Two | Palm wood or rattan; Egyptian |

Cut: fighting stick (no article), tahtib and silambam (arts, not weapons), Jedwart stave (a bladed polearm).

### Short sticks and martial-arts weapons

One-handed sticks under a metre, often used in pairs, with hooks, prongs or side handles for blocking, trapping and disarming.

| Name | Popularity | Overall | Weight | Hands | What sets it apart |
| --- | --- | --- | --- | --- | --- |
| Baston | 0.005 | 66–76 | ~250–600 | One or a pair | Eskrima or arnis stick, 1.9–2.5 thick; rattan (light), kamagong (dense), bahi |
| Tonfa | 0.005 | 38–51 | ~500–700 | A pair | Side handle a third down; lies along the forearm; handle hooks |
| Jitte | 0.005 | 30–61 | ~400–700 | One | Iron shaft with a side hook (kagi) to catch a blade; police |
| Sai* | 0.22 | ~45–55 | ~500–1000 | A pair | Three blunt iron prongs; side prongs trap and disarm |
| Tanbō | 0.0007 | <100 | ~200–400 | One or two | Short staff; joint locks and chokes |
| Tekkan | 0.004 | ~45–60 | ~700–1200 | One | Iron truncheon shaped like a blunt wakizashi |
| War fan | 0.005 | ~25–35 | ~300–900 | One | Tessen: iron-ribbed folding fan or a solid iron fan-shaped club; thrown; gunbai the large open fan |
| Yawara | 0.002 | 15–25 | ~50–150 | One | Rod showing both ends of the fist; cord, claws or studs |
| Kubotan | 0.002 | 13–15 | ~50–60 | One | 1.3 thick; a keychain; pressure and wrist locks |
| Eku | 0.005 | ~150–170 | ~1500–2000 | Two | An oar; stub article |

Cut: espantoon (a police club, the truncheon covers it).

### Whips

A handle and a flexible lash, cracked or swung; a heavy one cuts skin. Most are for animals, riding or punishment.

| Name | Popularity | Handle | Lash | Overall | Weight | Hands | What sets it apart |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Whip* | 5.70 | 20–53 | 100–600 | ~120–650 | ~150–700 | One | Generic. Thong, fall and cracker; the crack is a sonic boom |
| Bullwhip | 0.12 | 20–30 | 100–600 | 100–600 | ~200–700 | One | Single tapered braided thong; replaceable fall; may be shot-loaded |
| Stockwhip | 0.009 | ~40–60 | 91–305 | ~130–360 | ~200–500 | One | Handle joined by a keeper; fall ~60, cracker ~10 |
| Sjambok | 0.02 | in one piece | 90–150 | 90–150 | ~300–600 | One | Rolled hide, 2.5 tapering to 1; heavy, cuts |
| Knout | 0.03 | 35 | 70 | ~105 | ~400–800 | One | Rawhide belt with a hardened beak-like end; pleti the 3-tailed form |
| Nagaika | 0.001 | 44 | ~40–60 | ~85–105 | ~300–500 | One | Short thick braid, 1.1 thick; a hand loop; volkoboy with a metal tip |
| Scourge* | 1.35 | ~20–40 | ~40–60, several | ~60–100 | ~300–600 | One | Many thongs, often with balls, bone or spikes (scorpion) |
| Cat o' nine tails | 0 | 91 | 60–75, nine | 152 | 370 | One | Naval; knotted cord; made to cut |
| Chain whip | 0.003 | ~15 | 7–13 rods and a dart | ~100–250 | ~600–1200 | One | Rods joined by rings with a dart: hits, hooks, binds |
| Riding crop* | 0.13 | in one piece | a leather tongue | ~50–75 | ~100–300 | One | No lash; a loaded hunting crop has lead in it |
| Quirt | 0.06 | ~20–30 | ~40–60 | ~60–90 | ~150–300 | One | Short braided rawhide; romal the long one on the reins |

Cut: urumi (a flexible sword: a blade), kurbash (Egyptian sjambok).

### Fist weapons

Worn on or held in the hand, adding weight and a harder face to a punch; the sap is a short weighted club.

| Name | Popularity | Size | Weight | What sets it apart |
| --- | --- | --- | --- | --- |
| Brass knuckles | 0.07 | ~10 across | ~150–400 | Rings round the fingers, a palm grip; iron, brass, lead or wood; spiked forms |
| Blackjack | 0.20 | 30.5 | ~200–450 | Lead in a leather cylinder or ball on a short shaft; sap (flat), cosh, life preserver |
| Cestus | 0.01 | a glove | ~200–500 | Greek and Roman boxing thongs; Roman ones with metal studs |
| Tekkō | 0.0009 | ~10 across | ~200–400 | D-shaped bar, no finger dividers, often three knuckle spikes; tekkō-kagi claws |
| Vajra-mushti | 0.0 | ~10 across | ~200–400 | Indian; small knuckle spikes. **The war form with blades moves to `blade`** |

Cut: life preserver (no article; a sap variant).

### Tools used as weapons

Work tools that can hit, to be weapons until there are trades for them and tools in their own right later, as with the axes.

| Name | Popularity | Head | Haft | Weight | Hands | What sets it apart |
| --- | --- | --- | --- | --- | --- | --- |
| Hammer* | 6.51 | 907–1814 | 25–35 | 907–1814 | One | Face and a peen, claw or wedge |
| Mallet* | 0.67 | ~600–1500 (wood) | ~25–35 | ~700–1600 | One | Wooden or rawhide head; beetle the big one |
| Sledgehammer | 0.42 | 1000–9000 | 50–100 | ~1500–10000 | Two | Octagonal faces; club hammer the small one-handed form |
| Pickaxe | 0.27 | ~1500–3000 | 91 | ~2000–3500 | Two | Point and a flat blade, or two points |
| Splitting maul | 0.003 | 2700–3600 | ~80–90 | ~3200–4200 | Two | Hammer face and a wedge |
| Crowbar | 0.48 | none | ~60–150 | ~1500–5000 | One or two | Hexagonal steel with a curved, notched end |
| Shovel* | 4.04 | ~800–1500 | ~70–110 | ~1500–2500 | Two | Broad sheet steel blade; entrenching tool |
| Threshing flail | 0.0007 | 100 × 3 (swingle) | 150 | ~1000–1600 | Two | Handle 150 × 3, swingle on a thong |

Cut: pickaxe handle (it shares the pickaxe article), kama and kuwa (a sickle and a hoe: blades and tools for later).

## Properties the generator can vary

From the articles' parts and head shapes, as for blades: a row allows some of each, and a roll picks within it.

- **Head kind:** plain shaft, thickened end, knob or ball, disc, pear, flanged (4–8), spiked ball, spiked cylinder, studded, hammer face (flat, crowned, or split into 3–4 points), beak or pick (straight or down-curved), weight on a chain or cord, lash (one tail or many), knuckle bar, prongs (sai), side handle (tonfa), side hook (jitte).
- **Top:** none, short spike, long spike (Lucerne, morning star).
- **Back** (side heads): none, beak, spike, hammer, axe blade (czekan), fluke.
- **Head material:** wood (root knob, hardwood), stone, bronze, iron, steel, lead (loaded); haft: ash, oak, hickory, blackthorn, rattan, bamboo, palm, iron, steel.
- **Haft fittings:** langets, iron bands, ferrule, butt spike, rondel, rings, lanyard or wrist strap, leather or cord grip, hook to hang it from a belt or saddle.
- **Cross-section** (sticks and staves): round, square, hexagonal, octagonal; tapering to the ends or to the tip.
- **Flexible joins:** chain, rope, leather thong, rings between rods; the number of sections (2, 3, 7, 9, 13) and of heads or tails (1, 2, 3, 5, 9).
- **Whips:** braided leather, rawhide, rope; tails 1 to 9; knots, balls, bone or spikes on the tails; a fall and cracker.
- **Decoration:** carving, brass tacks, inlay, engraving, beads, a feather tassel, soot-black finish, a monogram on the face.
- **Hidden parts:** a spike under a makila's top, a blade in a jitte or walking stick, a chain in a chigiriki: kept for later as surprises.

## Proposed size grids

As with blades, only listed cells are made, so nothing is rolled and thrown away. Lengths here are the whole weapon, in cells of 20 cm, as `blade` counts them.

| Build | Head | Haft | Generic name | Specific names that fit |
| --- | --- | --- | --- | --- |
| Shaft, no head | — | 10–30 | Fist stick | Kubotan, yawara |
| Shaft, no head | — | 30–100 | Stick, Truncheon | Baston, tanbō, lathi, singlestick, tekkan |
| Shaft, no head | — | 100–170 | Short staff | Jō, hanbō (low end), naboot, makila |
| Shaft, no head | — | 170–280 | Staff | Quarterstaff, bō, gun |
| Thickened end | 10–40 | 30–60 | Club | Rungu, knobkerrie, patu, cudgel |
| Thickened end | 20–60 | 60–100 | War club | Shillelagh, waddy, gunstock |
| Thickened end | 40–80 | 80–160 | Great club | Kanabō, ōtsuchi's shape in wood |
| Head on top | 5–15 | 30–70 | Mace | Flanged mace, pernach, bulawa, morning star (short) |
| Head on top | 10–25 | 70–150 | Long mace | Goedendag, plançon, gada (long), morning star (long) |
| Head at the side | 8–25 | 30–80 | War hammer | Horseman's pick, obuch, sagaris, hammer (tool) |
| Head at the side | 10–30 | 80–150 | Maul | Maul, sledgehammer, pickaxe, splitting maul |
| Head at the side | 15–40 | 150–200 | Pole hammer | Lucerne hammer, bec de corbin, poleaxe (already in `blade`) |
| Head on a join | 5–15 | 20–70 | Flail | Kisten, flail, nunchaku (a stick as the head) |
| Head on a join | 10–100 | 100–180 | Great flail | Military flail, two-section staff, threshing flail |
| Weight on a cord | — | (cord 30–600) | Chain weapon | Kusari-fundo, slungshot, surujin, meteor hammer, rope dart |
| Lash | (lash 40–600) | 15–60 | Whip | Every whip; short lashes are crops and quirts |
| Worn on the hand | — | — | Knuckles | Brass knuckles, tekkō, cestus, vajra-mushti |

## Proposed damage splits (cut / stab / blunt per mille)

Worked out from the head's parts, as `combat::Split` does for side heads. First guesses. Rigid heads never pass 10% cut (owner's line); whips may.

| Head | Split | Notes |
| --- | --- | --- |
| Plain stick or staff | 0 / 100 / 900 | Thrusts with the end |
| Thickened end, knob, ball, solid head | 0 / 0 / 1000 |  |
| Flanged | 0 / 50 / 950 | Plus something against plate (see questions) |
| Studded | 0 / 100 / 900 |  |
| Spiked ball or cylinder | 0 / 300 / 700 | A top spike adds 200 stab |
| Hammer face | 0 / 0 / 1000 | Split into points: 0 / 100 / 900 |
| Beak or pick behind a face | +400 stab | Horseman's pick about 0 / 500 / 500 |
| Pick alone (pickaxe) | 0 / 600 / 400 |  |
| Weight on a chain or cord | 0 / 0 / 1000 | Spiked weight 0 / 250 / 750; a dart 0 / 800 / 200 |
| Single lash | 400 / 0 / 600 | Bullwhip, stockwhip |
| Heavy hide (sjambok, knout) | 300 / 0 / 700 |  |
| Knotted or barbed tails (cat, scourge) | 600 / 0 / 400 |  |
| Knuckles | 0 / 0 / 1000 | Spiked 0 / 200 / 800 |
| Shovel | 0 / 100 / 900 | Struck with the flat; its edge is too blunt to count as a blade |

## Against armour and other effects the articles stress

- Maces, flanged especially, and hammers were made to beat plate: flanges dent and bind rather than slide; a hammer's split face doesn't glance off; a beak or top spike punches through; blows carry through helmets as concussion.
- Flails and three-section staves strike round a shield or a parry, but recover slowly after a blow or a miss.
- Chains, cords, hooks and prongs entangle or catch weapons and limbs to disarm, trip or pull riders down (nunchaku, kusari-fundo, chigiriki, meteor hammer, jitte, sai, tonfa's handle, a war hammer's back spike, bec de corbin, Lucerne hammer).
- Many are thrown or shot out and pulled back: knobkerrie, rungu and waddy (already ranged items), aklys on a strap, rope dart and surujin, the war fan.
- Whips reach far (1 to 6 m) but do little through clothes, let alone armour; heavy ones cut bare skin.
- Staves block and sweep; short sticks lock joints and choke.
- Clubs are what any stick or branch becomes, and work tools (hammer, maul, pick, crowbar, shovel) all fight when nothing else is to hand.

## What the sources didn't say, and what to do

| Gap | Decision proposed |
| --- | --- |
| Head sizes (0 of 85 articles gave a head's length) | Work out from museum records for European maces and hammers (`w`), estimate the rest; weight comes from volume as for blades |
| Weights (8 of 85) | Worked out from volume and density in code, calibrated to the museum pieces: a one-handed mace 0.6–1.6 kg, a horseman's hammer about 1 kg, a long hammer 2.6 kg |
| Flail chain lengths and head weights | Met pieces give overall and head-with-chain; first guesses from them |
| Whip and staff weights | Worked out from leather or wood volume |
| How far a whip's reach goes in play | Settled: the lash plus reach, at most 3 m |
| Concussion, disarming, pulling riders down | Rules that don't exist yet (injuries, disarming, mounts): notes for later. Entangling uses the ranged plan's Tangle now |
| Several Japanese and Filipino weapons are stubs (eku, tekkan, naboot, surujin) | Estimated; few enough to keep |
| Many European flails may be 19th-century fakes | Keep them: it's a game; mark as less common in Europe |

## Questions for the owner

1. **Hidden parts' minimum skill:** the hidden part can come up once the weapon skill is past 25%, the chance growing with skill as aim's does. Is 25% right?
2. **The cestus:** held in the hand like the other knuckledusters, or worn on the hands as a glove (the Hands armour place)?
