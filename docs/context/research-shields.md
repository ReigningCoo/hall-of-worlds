# Research: shields

Bucklers and fist shields, round shields, kite and heater shields, long and curved shields, tower shields and pavises, and hide, wicker and cane shields from every continent. Researched 2026-12-01 for the owner's review; nothing is built yet. When code follows, the code wins over this file.

## Method

Wikipedia's Shields category is small: walked to depth 4, it gave 63 pages, of which 42 are real kinds of shield or their parts (the rest are riot and ballistic shields, heraldry, physics and named mythical shields). A seed list of 80 likely names found almost none missing, so shields are a thin topic on Wikipedia. Two passes made up for that:

- **Items:** 46 articles (42 shields, 3 parts, the general Shield article) read by Claude Opus through the API, quoting what it found in 31 fields. A script checked every quote against its article: 630 checked, 2 failed, 7 choices given without a quote (treated as hints).
- **Overviews:** 16 articles on periods and formations (Viking Age arms and armour, Roman military personal equipment, Hoplite, Chinese armour, Mughal weapons, Aztec warfare, Ancient Celtic warfare, Anglo-Saxon warfare, Shield wall, Testudo formation, Historical European martial arts and others) read for every shield they name: 231 facts checked, 1 failed.

Ngram ranking was little use: most shield names are rare in books, and the commonest have other meanings (taming, scutum, mantlet, kite), so names were kept or cut by hand. Wikipedia gives few weights and fewer sizes for European shields, so museum records found by web search (the Met, British Museum, V&A, Royal Collection, Philadelphia, Saint Louis, Walters) fill them (marked `w`), and weights for the rest are worked out from the area of the face and what it is made of (`=`). Tools and data: `~/.claude/research-tools/shields/`.

## Reading the tables

Sizes in cm (height × width as held; one figure is a diameter), weights in g. A plain number comes from a checked quote; `~` is an estimate; `=` is worked out from sourced numbers; `w` is from a museum record or other web source, not Wikipedia. Names cut from each family are listed under it.

## Owner's answers to the review (2026-12-01)

- **Which shields:** every shield that can be held, all families included (parrying shields, the lantern shield and ceremonial ones too). A shield that historically buckled to the forearm to keep the hand free is still held in the hand in the game. No two-handed weapons and no dual wielding with a shield. Out: standing shields too big to hold (the Erfurt shield, mantlets).
- **Skill leaves:** keep the four (Buckler, Round Shield, Kite Shield, Tower Shield).
- **Blocking:** the shield's leaf gives the Defence power, by facing (proposal 1): front and shield side, half on the weapon side, none from behind.
- **Missiles:** a chance to block from how much of the body the shield covers on that side. A ranged attacker's skill well above the defender's Defence lowers it. If the shooter is the defender's target and the defender can see the missile coming, the chance rises a lot.
- **Shield harm:** wait for item durability (in that TODO).
- **Bashing:** an unarmed attack with extra blunt harm, between a dedicated hand weapon and the bare hand.
- **Hands:** a shield takes its hand entirely: nothing else can be held in it. A larger shield can be worn on the back for passive defence from behind, but it makes moving and defending normally harder.
- **Placing:** dropping a shield sets it on the ground as an item giving cover in the direction faced, not in a bag. Placing it or picking it up again takes a couple of seconds, while the bearer is open to attack.
- **Materials:** add poplar, parchment and feathers.
- **Mobs:** goblins with hide shields, orcs with round shields, town guards with heaters, for now; mob and NPC equipment generation gets better later.
- **New: a Defence ability** that can be toggled, on the action bar under the usual rules (automatic use, bar order). When it fires, it raises the parry with the shield (or with the weapon when there is no shield). It costs time, makes attacking harder, and slows movement while it recharges, by the shield's size against the bearer's: a buckler costs almost nothing, a kite shield much more.

## What the game already has

- **Skills:** Defence has four shield leaves, Buckler, Round Shield, Kite Shield and Tower Shield (`skill/branches/defence.rs`), which can be specialised.
- **Combat:** a fighter's Defence power comes from the main weapon's Defence skill (`combat/fighter.rs`, `defence_power`), and it lowers harm in stage 2 (`combat/damage.rs`, `past_defence`) and moves aim (`combat/aim.rs`). There is no blocking and nothing held in the off hand defends yet.
- **Where blows land:** `shared::hit_location` already knows the attacker's side (`Sector`: Front, Flank left or right, Rear), which is what a shield's cover needs.
- **Materials:** linden, alder, fir, spruce, willow, ash, oak, rattan, bamboo, rawhide, leather, hardened and buff leather, linen, silk, horn, bronze, iron, steel, brass, silver and gold all exist (`material.rs`). Missing: poplar, parchment, feathers, tortoiseshell and mother-of-pearl.
- **Looks:** `armour/shoulders/heraldry.rs` already makes a simple coat of arms "for ailettes now and shields and surcoats later"; decor already hangs painted shields on walls (`decor/hanging.rs`).
- **Waiting for shields** (owner's decisions, kept as they are):
  - Pila and angons that hit a shield fall out at once, lowering the bearer's Defence for about 5 seconds.
  - Shields may hold ammunition only when their data says so (five plumbatae in the hollow, three or four throwing irons behind), with the space shown in the middle of the inventory screen.
  - Flails and three-section staves get round part of a shield's block, with a slower recovery after each blow.
  - From the ranged research: francisca and waddy split shields; crossbow bolts pierce them; nets snag them.

## Families and what the game can vary

### Bucklers and fist shields

Small shields held in the fist by a single grip behind the boss, at arm's length: a parrying tool that moves with the sword hand, not cover. Light enough to hang from the belt.

| Name | Size | Weight | Made of | Grip | What sets it apart |
| --- | --- | --- | --- | --- | --- |
| Buckler (generic) | 20–45 across | w1286–2270 | Steel, or wood and leather over iron | Fist grip behind boss | Protects the sword hand; deflects, binds, punches with face or rim; poor against missiles; hung from the belt. 1100–1600 |
| Targhetta (fist shield) | w30 × 30, w33 × 30 | w1286–1332 | Steel | Fist grip | Square or oblong Italian fist shield |
| Dhal | 20–61 across; w42–46 | w1435–1690 | Rhinoceros, buffalo, sambar, nilgai or elephant hide, lacquered; or steel | Two loops and a cushion | Indian; four bosses on the face; nearly flat to strongly domed; edge flat or rolled back; rhinoceros hide most prized |
| Peurise Teumaga | 24–35 across | ~1000–1600 | Cast brass or bronze | Rope handle | Acehnese; lathe-turned rings |
| Peurise Awe | 35–45 across | ~600–900 | Plaited rattan, cotton cover, brass rivets | Rope handle | Acehnese; rattan version of the above |
| Lantern shield | w34.6 × 40, 10 deep | w1360 | Steel | Gauntlet | Buckler with a lantern to blind, sometimes spikes and blades; probably for night patrols, not battle |

Cut: parmula (gladiators' small parma), Brahman silk shield (forty folds of painted silk: a curiosity), Stechschild (a duelling shield for trial by combat, no figures).

### Round shields

Round shields from about 45 cm to a metre, held by a centre grip behind a boss, or strapped to the forearm. The most widespread shield in the world from the Bronze Age to about 1700.

| Name | Size | Weight | Made of | Grip | What sets it apart |
| --- | --- | --- | --- | --- | --- |
| Round shield (generic) | 45–120 across, most 75–90 | =2100–5200 | Planks of linden, fir, alder or poplar; leather or rawhide cover; iron boss | Centre grip behind boss | Shield wall, bashing; less cover for the legs than a kite |
| Viking round shield | Gokstad 90–94 across, 8–9 mm tapering to 6 | =3400 (boss +w650, grip +w200) | Fir or linden planks butted edge to edge; rim of leather or iron | Centre grip | Timber that doesn't split and binds round blades; painted single colours or crosses and sun wheels |
| Targe | 45–55 across; w50–53 | w2551–2870 | Two thin layers of board crossed, cowhide face, brass nails, deerskin back, straw packing | Enarmes and a grip (dirk held in the shield hand) | Scottish Highland; concave; embossed; 16th century to 1746 |
| Rotella (rondache, rodela) | w55–61 across | w3895–4338 | Steel; or light wood boards covered in leather, metal plates or nails | Enarmes | Italian and Spanish swordsmen's shield, 15th–16th c.; parade ones embossed and gilt |
| Aspis (hoplon) | 80–100 across, rim 4–5, dish ~10; wood 25–40 thick | 6500–8000 | Thick wood, leather inside, bronze face or rim 0.5–1 mm | Argive grip: forearm through the porpax, hand at the rim | Rests on the shoulder; covers shoulder to knee and the neighbour's right; pushing in the phalanx |
| Clipeus | ~80–90 | ~5000–7000 | Vertical glued planks, painted leather both sides, stitched rawhide edge | Carried on the arm | Roman name for the round shield; pointed metal boss |
| Parma | 91 across (three Roman feet) | ~3000–4500 | Glued wood layers, leather, iron in the frame | Handle and boss | Roman light troops, cavalry and standard bearers |
| Chīmalli | ~50–70; some covered the whole body | ~1000–2000 | Wicker or wood, deer or ocelot hide, cotton, maize cane, feathers (up to 26,400), gold | Centre grip | Aztec; cuauhchimalli of wood, otlachimalli of maize cane; some fold |
| Taming | ~50–70 | ~1500–3000 | Wood, or tightly woven rattan; rattan edging | Centre grip | Philippine and Malay round shield |
| Rattan shield (tengpai) | ~60–80 | ~1500–2500 | Coiled rattan dipped in oil; rarely a metal boss | Arm loop and grip | Chinese and Korean; doesn't split (no grain); arrows and shot stick in it; tiger faces |
| Yetholm-type | ~60–70 | ~1000–1500 | High-tin bronze sheet 0.6 mm, edge folded back | Centre handle (110 mm grip) behind boss | Bronze Age; probably ceremonial: a replica was cut in two by a sword |

Cut: sciath (Irish round shield: no figures), Shardana round shield, Moro round shield (merged into taming).

### Oval, figure-of-eight and notched shields

Shields longer than wide with curved sides, between the round shield and the body shield.

| Name | Size | Weight | Made of | Grip | What sets it apart |
| --- | --- | --- | --- | --- | --- |
| Thyreos (thureos) | ~100–120 × 60–70 | ~4000–6000 | Wood covered with leather | Central handgrip | Celtic and Hellenistic oval body shield, flatter than the scutum; spine-like boss down the middle |
| Boeotian shield | ~90 × 70 | ~3000–5000 | Perhaps hide over wicker; none survives | Hand-held | Oval with a scoop cut from each side to thrust closer to the centre; lighter and cheaper |
| Figure-of-eight | head to foot | ~4000–6000 | Wicker frame, hide | Shoulder strap | Mycenaean; two lobes |
| Adarga | 69–80 long; w49 × 50, w89 × 75 | w1219 | Two or more layers of oryx or other hide, glued and sewn | Two grips held or strapped, a cushion under | Moorish light cavalry with the lance; two overlapping ovals (earlier round, then heart-shaped); extremely resistant |
| Pelta | ~50–70 | ~1000–2000 | Wicker covered in goat- or sheepskin, no rim | Central strap and handgrip near the rim; slung on the back | Thracian light troops; crescent with a notch |

Cut: Igbo wicker shield, Tswana hourglass shield, Pedi apron shield, Sotho shields (named only).

### Kite and heater shields

Strapped shields pointed at the bottom, for a rider's left side first, then everyone.

| Name | Size | Weight | Made of | Grip | What sets it apart |
| --- | --- | --- | --- | --- | --- |
| Kite shield | 91–152 high, ~0.45–0.5 as wide | ~4000–6000 | Laminated wood, gently curved, stretched hide or parchment face, iron boss and fittings | Enarmes, an extra hand grip, guige | 11th–13th c.; covers a rider's left shoulder to leg; carried on the back on the march |
| Flat-topped kite | ~90–120 high | ~3500–5000 | As the kite | Enarmes, guige | 12th c.; easier to hold upright without blocking the view |
| Heater shield | w87 high (Seedorf, c. 1200); ~60–90 × 0.7–0.8 as wide | ~2000–3500 | Thin wood, leather face, sometimes gesso, canvas or parchment; braced with iron | Hand strap and guige round the neck (not strapped to the arm) | Late 12th to mid-14th c., then tournaments; leaves the legs almost bare; heraldry |
| Bouche (tournament shield) | ~50–60 × 40–50 | ~2000–3000 | Wood, leather, gesso, paint | Hand strap, guige | Notch in the upper corner for the lance |
| Hungarian shield | ~70–100 high | ~2500–4000 | Wood, leather, paint; steel | Strapped | Rectangular at the bottom, the top sweeping up into a wing to guard head and neck from sabres; a point on the lower edge |

### Long and curved body shields

| Name | Size | Weight | Made of | Grip | What sets it apart |
| --- | --- | --- | --- | --- | --- |
| Scutum (rectangular) | 94–107 × 61–84; w105.5 × 41, curved 30 deep | 10000 (reconstructions w4500–5500) | Three glued layers of wood, 4.5–6 mm, canvas then calfskin; iron edging top and bottom; iron boss | Horizontal centre grip | Semi-cylindrical; wall and testudo; boss punches; painted by cohort |
| Scutum (oval, Republican) | ~120 × 65 | ~6000–10000 | As above, larger | Centre grip | Earlier and larger; a spindle boss down the length |
| Isihlangu | 150 long; w126–139 × 65–74 | ~3000–5000 | One pounded cow hide on a removable wooden staff (mgobo), two rows of contrasting hide strips | Handle on the staff; rested on its foot | Zulu war shield, tall enough to glance over; hooks the enemy shield aside; foot of the staff sharpened; colours by regiment |
| Umbumbuluzo | 110 long | ~2500–4000 | As the isihlangu, sturdier | As above | Smaller Zulu war shield |
| Kalasag | 150 × 50 | ~4000–6000 | Hardwood with rattan binding and resin | Centre grip | Philippine; Igorot ones with three prongs at the top (trip, pin) and two at the bottom |
| Klebit (keliau, terabai) | 110–130 long, ~40–50 wide | ~3000–5000 | Light carved wood in one piece, rattan bands; ironwood (terabai) | Grip carved out behind | Borneo; hexagonal; painted faces, tufts of hair |
| Baluse | 120 × 27 | ~2500–4000 | Wood with rattan bands | Grip behind a round knob | Nias; banana-leaf shape |
| Kurabit | ~100 × 30–40 | ~1500–2500 | Light wood, coconut-shell boss | Grip cut out above centre | Mentawai; slightly curved |
| Kanta | 110 long | ~2000–3000 | Wood, goat hair, shells, bone | Grip behind | Toraja; V-shaped along its length |
| Salawaku | ~90–110 × 15–25 | ~1500–2500 | One piece of wood, painted black, mother-of-pearl inlay | Handle on a rib down the back | Maluku; hourglass shape; catches and traps a blade; sharp rims strike |

Cut: Glagwa (bell-shaped hide shield of northern Cameroon: no size), Nguba (Congo basket shield: no size), Hielaman (Aboriginal bark shield: no size), Chinese hook shield (see parrying shields), Duo Qian Fang Pai (Ming bullet-stopping shield).

### Tower shields and pavises

Shields that stand on the ground, or that only a specialist carries.

| Name | Size | Weight | Made of | Grip | What sets it apart |
| --- | --- | --- | --- | --- | --- |
| Pavise | w100–127 × 52–54 | w5100–7569 | Wood, coarse canvas, gesso and paint; prominent central ridge | Set on the ground with a spike or a prop, or held by a pavisier | Crossbowmen and archers reload behind it; town arms, saints; mid-14th to early 16th c. |
| Hand pavise | w57–69 × 42–45 | w3230–3600 | As above | Grip; worn on the back | For hand-to-hand fighting and for men-at-arms' backs |
| Standing shield (Erfurt) | w171 × 73 | w22230 | Wood, painted | Propped | City arms; for walls and sieges |
| Mantlet | several people wide | ~20000–60000 | Wood, wicker, hide; some on wheels | Pushed or propped | Siege shelter: scenery rather than an item |

### Parrying shields and odd ones

| Name | Size | Weight | Made of | Grip | What sets it apart |
| --- | --- | --- | --- | --- | --- |
| Madu (maru) | ~60–90 tip to tip | ~500–900 | Two blackbuck horns joined by crossbars, steel tips, sometimes a small leather or steel plate | Crossbars as handle | Silambam; low stance; stabs, locks and disarms; Punjab ones all steel |
| Hook shield (gourang) | small | ~1000–1500 | Iron | Fist grip | Han dynasty; hooks top and bottom for catching halberds and spears; sometimes a spike |
| Qauata | ~100–120 | ~1000–1500 | Hardwood | Handle with a carved figure | Solomon Islands parrying shield or club; leaf-shaped head |
| Roromaraugi | 150 | ~1500–2500 | Very hard wood | Handle with a carved figure | Solomon Islands; sickle-shaped head with a spur |

### Parts

| Part | What it is | Figures |
| --- | --- | --- |
| Boss (umbo) | A domed or conical bowl over the hand, deflecting blows and punching; ornamental later; rare on non-round shields | w~650 g for a Viking iron boss; conical and spiked forms |
| Centre grip | A bar across the back behind the boss, held in the fist | w~200 g |
| Enarmes | Leather straps riveted through face and leather with square washers: the forearm through one, the hand on the other | |
| Argive grip | The porpax, a band at the centre for the forearm, and a handle at the rim | |
| Guige | A long strap, adjustable by a buckle, hanging the shield on the shoulder or neck or slinging it on the back; keeps it in place when struck or grabbed; frees both hands | |
| Rim | Stitched rawhide (shrinks as it dries), leather, iron, folded bronze or rattan; stops splitting | |
| Bouche | A notch for a lance in the upper corner | |
| Staff (mgobo) | A removable stick down an isihlangu, its foot sharpened | |

## Properties the generator can vary

- **Family** (which Defence leaf it trains): Buckler, Round Shield, Kite Shield or Tower Shield, from its shape and size (see the grids).
- **Shape:** round, oval, figure-of-eight, notched (Boeotian), crescent (pelta), kite, flat-topped kite, heater, Hungarian, rectangular, curved rectangular (scutum), hexagonal, long narrow (banana-leaf, hourglass, V), pronged (kalasag), horns (madu).
- **Face:** height and width from the grid for the shape; diameter for round ones.
- **Profile:** flat, dished (convex face), curved round the bearer (scutum 30 cm deep), ridged (pavise, kanta, salawaku), rolled-back edge (dhal).
- **Construction** (sets weight per area, toughness, how it breaks):
  - butted planks
  - glued layers crossed (laminated)
  - one carved piece
  - wicker frame with hide
  - coiled or woven rattan or cane
  - single pounded rawhide on a staff
  - layered hide sewn and glued
  - leather over wood
  - metal sheet over wood
  - all metal
- **Wood:** linden, fir, alder, spruce, willow (the soft woods that don't split, for planks); ash, oak and ironwood-like hardwoods only for carved one-piece shields; poplar would be new.
- **Facing:** none, rawhide, leather, linen or canvas, parchment, gesso and paint, a bronze skin, feathers.
- **Rim:** none, stitched rawhide, leather, iron, folded bronze, rattan binding.
- **Boss:** none, domed, conical, spiked, spindle (long, scutum), spine (thyreos).
- **Grip:** fist grip behind a boss, a single handle (no boss), enarmes, the Argive grip, a staff; a guige may be added to any but a buckler.
- **Extras:** spikes, a point on the lower edge, prongs, a lantern, a hollow holding darts (owner's rule), a lance notch.
- **Decoration:** paint in one or two colours, heraldry (the existing `Heraldry`), studs and nails in rings, embossing, inlays, feathers, hair.

Never made (the grids exclude these rather than rolling them):
- a buckler with enarmes or a guige
- a boss on a pavise, a kite or a heater
- an all-metal shield over about 65 cm across
- a rattan or hide shield with a spiked boss
- an Argive grip on anything but a dished round shield of 80 cm or more
- a standing shield that can be held in battle

## Proposed size grids

Steps of 5 cm, so each shape has a short list of allowed sizes.

| Shape | Family | Height | Width | Grip | Constructions |
| --- | --- | --- | --- | --- | --- |
| Round, small | Buckler | 20–45 across | | Fist grip | All metal, layered hide, leather over wood, rattan |
| Square fist shield | Buckler | 30–35 | 30 | Fist grip | All metal |
| Round | Round Shield | 50–100 across | | Fist grip, enarmes, Argive (80+ and dished) | Planks, laminated, leather over wood, rattan, layered hide, metal over wood; all metal only to 65 |
| Oval, notched, figure-of-eight | Round Shield | 70–110 | 0.6–0.75 of the height | Fist grip, single handle | Planks, laminated, wicker with hide |
| Crescent (pelta) | Round Shield | 50–70 | 0.8–1.0 | Strap and grip | Wicker with hide |
| Adarga | Round Shield | 50–90 | 0.85–1.0 | Two grips | Layered hide |
| Kite | Kite Shield | 90–130 | 0.45–0.55 | Enarmes and guige | Laminated, leather over wood |
| Flat-topped kite | Kite Shield | 85–120 | 0.5–0.6 | Enarmes and guige | Laminated, leather over wood |
| Heater | Kite Shield | 60–90 | 0.7–0.8 | Hand strap and guige | Laminated, leather over wood |
| Hungarian | Kite Shield | 70–100 | 0.5–0.6 | Enarmes | Laminated, leather over wood, all metal (small) |
| Curved rectangular | Tower Shield | 95–120 | 60–85 (flat) | Centre grip | Laminated |
| Long oval | Tower Shield | 100–150 | 0.45–0.6 | Centre grip, staff | Laminated, single rawhide on a staff |
| Long narrow (hexagonal, leaf, hourglass, V) | Tower Shield | 90–150 | 15–50 | Carved grip, handle | One carved piece, hardwood with rattan bands |
| Pavise | Tower Shield | 100–130 | 50–55 | Prop or spike; held | Laminated with canvas and gesso |
| Hand pavise | Tower Shield | 55–70 | 40–45 | Grip | Laminated with canvas and gesso |

**Weight** from the face and what it is made of, plus fittings, checked against the museum figures:

| Construction | kg per m² of face | Checked against |
| --- | --- | --- |
| Rattan or cane, wicker with hide, single rawhide | ~4–6 | Rattan "light but durable"; isihlangu "large, lightweight" |
| Butted planks, 8 mm, soft wood | =4–6 | Gokstad Ø 92: 2.5 kg of board + 0.65 boss + 0.2 grip = 3.4 |
| Layered hide | =6–10 | Adarga w6.4; dhal w9–11 |
| Laminated with canvas or leather | =7–13 | Scutum reconstructions w~7; pavises w11–13.5 |
| Leather over thick board | =11–14 | Targe w13–14; aspis =11 |
| All metal (steel 2–3 mm) | =16–22 | Rotella w16; steel buckler w18–19; Wrexham buckler w22 |
| Standing shields | =18 | Erfurt w17.8 |

## How shields work in a fight (proposals)

The sources agree on these points:
- a shield is first an active defence (each blow met, ideally with the boss) and only second cover
- its cover is on the shield side and in front, little on the weapon side, none behind
- small shields do almost nothing against missiles, large ones nearly everything
- planks split under axes and heavy blades, and rims, rawhide and layering are there to stop that
- arrows and pila stick in shields
- shields punch with the boss or rim, push, hook and trap
- they are tiring: rested on the shoulder (aspis), on a staff (isihlangu), on the ground (pavise), or slung by the guige

Proposals:

1. **Blocking with a shield:** while a shield is held, the Defence power for a blow from the front or the shield side uses the shield's Defence leaf (Buckler, Round Shield, Kite Shield, Tower Shield) instead of the weapon's, when that is higher. On the weapon side it counts at half, and from behind not at all. A buckler counts the same on both sides, as it moves with the sword hand.
2. **Cover:** a blow that gets past Defence but lands on a place the shield covers from that side hits the shield instead of the body. The covered places come from the shield's face against the body's layout (`hit_location`): a buckler covers only the shield hand, a 50 cm round shield the torso, a 90 cm round shield shoulder to thigh, a kite the shoulder to the shin on its side, a tower shield all the front but the top of the head and the feet. The same cover stops missiles from the front and shield side, even when the bearer is unaware, as the shield is simply in the way.
3. **The shield takes the harm:** a blow or missile stopped by the shield harms the shield instead, by its damage type against the construction:
   - blunt against wood dents and cracks
   - cut against planks splits them along the grain (axes, falcata, francisca)
   - stab pierces (crossbow bolts)
   - rattan and hide don't split
   - rims and layering slow everything
   
   This needs item durability (an existing TODO), so until then shields don't wear.
4. **Stuck missiles:** arrows and javelins that stop in a shield stay in it, adding their weight until pulled out (an action). Pila and angons follow the owner's rule.
5. **Bashing:** a shield can strike with its boss or rim (blunt), or its spike or point (stab), as an off-hand attack on the Unarmed skill or its Defence leaf. A bash staggers rather than wounds: the target's next action waits a little.
6. **Hooking and trapping:** the isihlangu hooks an enemy shield aside, and the salawaku, madu and hook shield catch a weapon. A success leaves the enemy without the shield's or weapon's Defence for a moment. This is later, with the blunt plan's ensnaring.
7. **Weight:** a shield's weight counts towards what is carried, and asks for Strength by its weight through `shared::requirement`, as armour does (below the requirement, its block counts for less).
8. **Hands:**
   - every shield is held in the off hand, except a pavise set on the ground
   - a targe or enarmes shield leaves the hand able to hold a dagger or a torch as well (the targe's dirk)
   - a two-handed weapon can't be used with a held shield, but a shield on its guige can stay slung on the back, covering the back as a blow from behind would meet it
9. **Pavises:** set down in front of the bearer as a placed thing (like a campfire), they give full cover from that side to whoever crouches behind, and can be picked up again. Mantlets stay scenery.
10. **Shield walls:** in a formation, a neighbour's shield covers the weapon side (the aspis covers the next man's right). This is later, when mobs fight in groups.
11. **Noise:** a blow on a metal shield rings (the parma was beaten in the Pyrrhic dance), so a metal shield's blocks are louder than wood or hide (`shared::noise`).

## Looks

- **Faces:** shields are mostly painted. Simple ones have one colour, quarters, crosses or sun wheels. Heater shields, pavises and kites carry heraldry (the existing `Heraldry`). Regional ones have their own motifs: Zulu hide colours by regiment, Dayak faces and hair, Indian lacquer with four bosses, Aztec feathers, Highland nails and embossing.
- **Model parts:** face, rim, boss, grip or enarmes seen from behind, guige, the isihlangu's staff and strips, spikes, prongs, the madu's horns.
- **Worn:** held on the off arm. On the back by the guige, kites sometimes upside down. A buckler on the belt.

## What the sources didn't say, and what to do

| Gap | Decision |
| --- | --- |
| Kite and heater shields' weights: none measured | Work them out from face and construction (laminated with leather, ~8–11 kg per m²) |
| Most regional shields' weights | Work them out the same way, marked `=` or `~` |
| Scutum weight: 10 kg in Wikipedia, 4.5–5.5 kg in reconstructions | Use ~7 kg (between), as the proposal's laminated rate gives |
| Thickness of most shields | Use the construction's usual board (6–9 mm planks, 3 layers of 2 mm laminated, 3–5 mm hide), only for the model and durability |
| How long a shield lasts against blows | Leave until item durability exists |
| Boss sizes | One per shield size: about a quarter of the diameter, 13–20 cm |
| Exactly what each size covers | Work it out from the face against the body layout (proposal 2), not from sources |

## Questions for the owner

1. **Which shields:** all the families above, or leave out some, such as the parrying shields (madu, hook shield, qauata), the lantern shield, or ceremonial and ritual ones (the Yetholm bronze shields, the Aztec birth-ritual shields, Dayak shields with hair from hunted heads)?
2. **Skill leaves:** keep the four Defence leaves (Buckler, Round Shield, Kite Shield, Tower Shield), with ovals and adargas under Round and long narrow and Hungarian shields under Tower and Kite? Or add leaves, such as Parrying Shield, or Pavise for standing shields?
3. **Blocking:** use the shield's leaf for Defence power from the front and shield side, at half on the weapon side and none from behind (proposal 1)? Or should a shield be a separate block roll before Defence?
4. **Cover against missiles:** should a shield stop missiles on its side even when the bearer doesn't know they are coming (proposal 2)?
5. **The shield takes the harm** (proposal 3): wait for item durability, or give shields their own simple hit points now that break them?
6. **Bashing** (proposal 5): add a shield bash now, on Unarmed or on the shield's leaf? Should it stagger?
7. **Hands** (proposal 8): may a strapped shield's hand also hold a dagger or torch? Should a shield slung on the back cover the back?
8. **Pavises** (proposal 9): placed on the ground as cover, in the first shield PRs or later?
9. **Missing materials:** add poplar, parchment and feathers, or make do with what the game has?
10. **Mobs:** which kinds and bands carry shields (goblins with hide shields, orcs with round shields, town guards with heaters), or leave that to a later PR?
