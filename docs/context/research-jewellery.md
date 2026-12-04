# Jewellery and lapidary work: research for a crafting panel

Research for a Jewellery crafting panel in which every tool is a step with its own sub-skill (as Alchemy's Mortar, Retort, Alembic and Cooking's Knife, Pan, Cauldron). Covers pre-modern hand work (ancient to about 1700), with modern facts kept only where they also hold for hand work.

**Method.** 64 English Wikipedia articles were fetched (48 on trades and techniques, then 16 more on ring forming, cords, the eleven game gems and the fantasy metals). Claude Opus read each one through `research-tools/llm.py` and returned facts as `{field, value, quote}`. A script checked every quote against its article: **1,094 of 1,096 quotes were found word for word**. The other 2 were empty "nothing relevant" answers, for *Annealing* and *Leather crafting*, which are both modern or off topic. The scripts and data are in `C:\Users\rycoc\.claude\research-tools\jewellery\`: the title list is `chosen.txt`, the checked facts grouped by field are in `data/facts.txt`, and every fact with its quote and status is in `data/collated.json`.

**Marks:**
- **s**: sourced. A checked quote supports it; the article is named in brackets.
- **w**: worked out from sourced facts.
- **e**: an estimate or general knowledge that no fetched article supports.

---

## 1. Tools

| Tool | Stage | What it does | Mark | Sources |
|---|---|---|---|---|
| Crucible (clay; Roman ones conical, set in charcoal) | melting, alloying | Melts metal. Brass was made in a lidded crucible by cementation (copper with calamine at about 900 °C); bronze from copper and tin | s | Crucible |
| Blowpipe (blown by mouth) | melting, joining | Directs heat on a crucible from above, and onto work being soldered or annealed | s | Crucible, Silversmith, Filigree |
| Charcoal forge or hearth with bellows | heating | Heat for annealing and soldering | s | Silversmith, Cupellation |
| Charcoal block (pitted) | joining, granulation | Holds small pieces while they are melted into grains or soldered | s | Filigree |
| Ingot mould; stone or clay two-part mould | casting | Gives a bar to work from, or a cast piece | s | Ingot, Jewellery |
| Lost-wax: wax model, clay investment | casting | Makes small cast pieces (pendants, bangles, gold wire ornaments). Sprues are cut off and the metal reused | s | Lost-wax casting |
| Hammers (forming, planishing, rounded steel, chasing); anvil, stakes, swage blocks | forging, shaping | Shape sheet and bar cold. A planishing hammer on a stake smooths; a rounded steel hammer leaves a hammered texture | s | Silversmith, Goldsmith, Planishing, Jewellery |
| Rawhide or wooden mallet | shaping | Works soft metal without marring it | s | Rawhide, Planishing |
| Draw plate, draw tongs, vice (draw bench for thick wire) | wire | Pulls wire through tapered holes. Holes can be round, square, oval, half-round or hexagonal. A plate has 20 to 30 holes | s | Draw plate, Wire drawing |
| Mandrel or triblet (tapered rod); ring size stick | shaping | A ring is hammered down the mandrel to make it round and to size. Wire is coiled round a mandrel and cut into rings | s | Mandrel, Granulation |
| Saw, file | shaping | Cuts sheet and bar; a file tapers wire ends and cleans castings | s | Silversmith, Draw plate, Lost-wax |
| Solder, borax flux, brush | joining | Silver (hard) solders in grades by melting point; borax lets the solder flow; joints filled by capillary action | s | Soldering, Borax, Flux |
| Pickle (dilute acid) | cleaning | Removes the oxide left by heating copper and silver | s (modern acid; older pickles not stated) | Pickling |
| Gravers: square or V, flat, round, knife, ring graver; sharpening stone | decorating | Cut lines, inscriptions (the ring graver cuts inside rings), wriggle cuts and bright cuts | s | Engraving, Graver |
| Chasing and repoussé punches (liner, planisher, doming, matting), chasing hammer, pitch bowl | decorating | Relief worked from the back (repoussé) and refined from the front (chasing). No metal is lost | s | Repoussé and chasing |
| Burin plus niello, fired | decorating | Black inlay in engraved lines | s | Niello |
| Pliers, tweezers; agate mortar; kiln | decorating | Bend cloison wire; grind enamel to powder; fire the enamel | s | Cloisonné |
| Lapidary saw (string saw; harder stones need a diamond-edged one); chisel | gem cutting: rough | Trims the rough. A chisel used to break off usable pieces; a sharp blow cleaves along a plane | s | Lapidary, Facet, Diamond cutting |
| Dop stick with dopping cement or hard wax | gem cutting | Holds the stone during grinding and polishing | s | Lapidary, Cabochon, Facet |
| Grinding wheel | gem cutting | Grinds the dome of a cabochon | s | Gemstone, Cabochon |
| Lap (iron, lead or pitch plate charged with abrasive); jamb peg (wooden dop in a holed plate to set angles); scaif (the diamond wheel) | gem cutting: facets | Grinds and polishes facets at set angles | s | Lapidary, Lapping, Facet, Diamond cut |
| Bow drill or strap drill, with a hard bit and abrasive | gem cutting, beads | Drills beads and stones for stringing, and cuts engraved gems | s | Bow drill, Engraved gem, Diamond (gemstone) |
| Polishing wheel or felt with tripoli or rouge; pumice first | finishing | Polishes metal and stone | s | Rotten stone, Lapidary |
| Burnisher (hardened, polished) | setting, finishing | Pushes metal over a stone; brightens a surface without removing metal | s | Burnishing, Engraving |
| Loupe or magnifying glass | checking | Checks the cut and the claws. Ancient cutters show no evidence of lenses | s | Lapidary, Prong setting, Engraved gem |
| Cupel and touchstone (assay) | assaying | Tests purity; cupels absorb lead | s for the cupel; the touchstone article is missing | Cupellation, Crucible |
| Knotting board, pins, dowel; the hands | cord | Hold cords while they are braided or knotted (square knots, half hitches) | s | Macramé, Braid |

---

## 2. Processes in order

### Ring (band)
1. **Melt** the metal in a crucible on charcoal, then **cast** it as a small ingot or bar (s, Crucible, Ingot).
2. **Forge or draw** it into a bar, strip or wire. Shaped wire comes from shaped draw plate holes (half-round gives a domed band, square a square one) (s, Draw plate). It can also be **cast** whole by lost wax (s, Lost-wax casting).
3. **Anneal** whenever it work-hardens (s, Silversmith, Draw plate).
4. **Bend** it into a rough loop and **solder** it closed with borax flux (s, Mandrel, Borax).
5. **Hammer it down a mandrel** to make it round and to size, then check it on a size stick (s, Mandrel).
6. **Pickle** off the oxide (s, Pickling).
7. **Surface:** planish it smooth, hammer it for texture, engrave it, or make it from twisted wires (s; twisted bands: w from Torc and Jewellery).
8. **Make and solder the head or bezel** onto the shoulders (s, Ring, Bezel, Prong setting).
9. **Set the stone** (see below), then **polish** with tripoli or rouge, and **burnish** (s).

### Chain (cable, rope, box, snake)
1. **Draw wire**: anneal it, file the end to a taper, pull it through the holes, and anneal again after about 3 draws (s, Draw plate).
2. **Coil the wire on a mandrel and cut it into rings** (s for granule rings in Granulation; using the rings as links is w).
3. **Link and close** each ring, soldered for strength (w; the sources give no chain making steps).
4. Rope and plaited chains are **plaited by hand from fine wire** (trichinopoly chain) (s, Filigree). Box and snake links have no source (e).
5. **Fit a clasp** (s, Jewellery chain), then pickle and polish.
- Gauge (fine, medium, heavy) follows the wire size drawn (w).

### Torc
1. **Cast** a bar (decoration is begun by casting) (s, Torc).
2. **Forge** it to a square or X-section bar (s, Torc).
3. **Twist** it: a bar of square or X section, ribbon, several rods, or wire ropes twisted together (s, Torc). Anneal while twisting (w).
4. **Make the terminals** (formed separately, usually), then **join** them: buffers, balls, loops, beast heads (s, Torc).
5. **Bend** it into the open-front hoop, then **chase or engrave** relief near the terminals (s, Torc).
- Metals: gold, bronze, silver, iron; one had silver over an iron core (s).

### Pendant or amulet (medallion with gems, stations, cast charms)
1. **Cast** charms by lost wax (a lion pendant was cast this way at Uruk) or press sheet into a die (s, Lost-wax casting, Repoussé).
2. **Repoussé and chase** a medallion: anneal, set it on pitch, line the outline, punch from the back, refill and chase from the front (s, Repoussé).
3. **Engrave or niello** it (s, Niello: the Thai niello pendant sequence).
4. **Solder on bezels** for 1, 3, 4 or 6 gems and a **suspension loop** (s, Pendant, Bezel).
5. **Set the stones**, then **polish** (s).
- Stations: pendants or beads spaced along a strand (s for the beaded chaozhu pattern in Necklace; how stations are fixed is w).

### Leather cord (plain, braided, knotted)
1. **Prepare the hide**: rawhide is stripped, stretched, dried, rewetted and worked supple; tanning is not covered (s for rawhide, Rawhide).
2. **Cut a thong**: no source (e).
3. **Braid** it: three strands flat, or more for round and rope braids (s, Braid). Or **knot** it with square knots and half hitches on a knotting board (s, Macramé).
4. **Fasten**: no source (e).

### Cutting a gem
1. **Plan and mark** (s, Diamond cutting).
2. **Saw or cleave the rough**: a string or diamond-edged saw, or cleave along a plane by a blow (diamonds were grooved with another diamond, then split with a steel blade). Cleaving often spoiled stones (s, Lapidary, Diamond cutting, Facet).
3. **Dop** the stone with cement or hard wax (s, Lapidary, Cabochon).
4. **Grind** it to shape (s, Lapidary, Cabochon).
   - Cabochon: grind to a dome and bevel the back.
   - Faceted: grind at set angles on coarser grits.
   - Diamond: bruting (rounding the girdle), then blocking the main facets.
5. **Facet** on progressively finer laps, flipping the stone for the crown and the pavilion (s, Facet, Diamond cutting).
6. **Polish** with successively finer abrasives, finishing with tin oxide or rouge (s, Lapidary).
   - An emerald is oiled afterwards (s, Emerald).
   - Rubies and sapphires were often heated to improve their colour, which goes back to Roman times (s, Ruby, Sapphire).
- **Uncut** stones are polished only, as natural octahedral diamonds and Byzantine polished uncut stones were (s).
- **Weight lost:** diamonds rarely lose less than 50% in cutting (s). Other gems are not stated, but probably lose less (e).

### Setting a gem
- **Bezel or collet** (the earliest method), in three steps (s, Bezel):
  1. Shape a band to fit the stone.
  2. Solder it on.
  3. Set the stone in and press or burnish the lip over it.
  - Older bezels were a hole or slot with a thin lip bent over the stone. A cabochon's sloping side holds the lip; a faceted stone sits in a groove in the bezel.
- **Claws (prongs):** a head with 3, 4 or 6 claws is soldered on, and the claws are bent over the stone. V-shaped claws suit pear cuts; flat ones suit emerald cuts (s, Prong setting). The Tiffany six-claw solitaire dates from the 1880s (s), so claws are modern as the main setting (w).
- **Others:** a burnish or flush setting is drilled and burnished round the stone (s, Burnishing). Other historic settings are foil backing (Minoan onward), cloisonné cells (garnets), and drilling and stringing (s).

---

## 3. Abrasives by gem hardness

| Gem | Mohs | Notes | Abrasive needed | Mark |
|---|---|---|---|---|
| Onyx (chalcedony) | 6.5–7 | Banded; carved as cameos and intaglios; blackened with sugar and acid | Emery or corundum | e for the hardness; s for its use (Onyx) |
| Amethyst, Citrine (quartz) | 7 | Heat changes the colour: citrine is mostly heated amethyst | Emery or corundum | s (Amethyst, Citrine, Mohs scale) |
| Garnet | 6–7.5 | No cleavage, so it breaks into sharp pieces. Thin slices were set in cloisonné | Emery; garnet itself is an abrasive | s (Garnet) |
| Peridot | 6.5–7 | Oxidises from 600 °C, so keep it from the soldering heat | Emery or corundum | e for the hardness; s for the heat (Peridot) |
| Aquamarine, Emerald (beryl) | 7.5–8 | Emerald: poor toughness and many fissures, so usually cut as a cabochon, oiled after cutting | Emery or corundum | s (Aquamarine, Emerald) |
| Topaz | 8 | Perfect cleavage: it breaks if struck hard and needs more care than corundum | Corundum, emery, or diamond dust | s (Mohs scale, Topaz) |
| Ruby, Sapphire (corundum) | 9 | Durable. Star stones are cut as cabochons. Heat treatment is Roman or older | Corundum or emery cuts slowly; diamond is better | s for the hardness (Ruby, Sapphire); w for the abrasive |
| Diamond | 10 | Only diamond cuts diamond. Cleaves along 4 planes; hardness varies with direction | Diamond dust, on a lead plate or a scaif | s (Diamond cut, Diamond cutting) |

Other sourced points on abrasives:
- Emery (corundum with magnetite, mined on Naxos since antiquity) was the classic abrasive (s, Emery, Engraved gem).
- "Softer materials" can use silicon carbide, garnet, emery or corundum instead of diamond (s, Lapidary).
- Stones under Mohs 7 are scratched by dust, so they are cut as cabochons, where scratches show less (s, Cabochon).
- Polishing goes from pumice to tripoli (rotten stone), then rouge or tin oxide (s).

---

## 4. Cuts by period (game cuts in bold)

| Cut | First known | Mark (source) |
|---|---|---|
| **Uncut** (polished crystal) | Ancient, through the Byzantine period; diamond octahedra in India by the 6th century AD | s (Diamond cut, Filigree) |
| **Round** or **oval** cabochon | Ancient Egypt onward; it was the default before faceting | s (Lapidary, Cabochon) |
| Engraved or intaglio gems (round or oval) | Greece, 8th–7th century BC; cameos from the 3rd century BC | s (Engraved gem) |
| Drilled beads | 5th–4th millennium BC (Mehrgarh); diamond-drilled beads by 600 BC | s (Bow drill, Diamond (gemstone)) |
| Point cut | Mid-14th century, Europe | s (Diamond cut) |
| Table cut (the start of step cuts) | Mid-15th century | s (Diamond cut) |
| **Pear** (pendeloque, briolette) | c. 1476, Bruges | s (Diamond cut) |
| Rose cut | Mid-16th century, Antwerp | s (Diamond cut) |
| **Round** brilliant (Mazarin, then Peruzzi) | Mid to late 17th century; rounded squares until bruting | s (Diamond cut, Brilliant) |
| **Cushion** (old mine) | Early 18th century | s (Diamond cut) |
| **Emerald** (step cut with cut corners) | The corners are cut off because sharp corners cleave. As a named cut it is modern; step cuts grew from the table cut | s for the reason; e for the date |
| **Oval** faceted | Modern | e |
| **Princess**, **Trillion** | Modern (20th century) | e |

Two sourced cautions:
- Table-cut diamonds looked black, so coloured stones were preferred until the brilliant (s, Diamond cut).
- Gems became common in European rings only after 1150 (s, Ring).

---

## 5. Which tool decides which game option

| Game option | Decided by | Mark |
|---|---|---|
| Ring profile: domed, flat, knife, round, square | Draw plate hole shape (round, square, half-round) or stake and swage block, then forging | s for shaped wire and swage blocks; w for the mapping |
| Ring width: thin, medium, wide | Bar or strip size forged or drawn; how much metal | w |
| Surface: plain | Planishing hammer, then polish | s |
| Surface: hammered | Rounded steel hammer, left unplanished | s (Jewellery) |
| Surface: engraved | Graver (the ring graver for inside inscriptions) | s |
| Surface: twisted | Twisting the bar or wires, then bending and soldering | w (from Torc) |
| Settings 0–5, claw or bezel | Solder heads or bezels on, then a burnisher or pusher (setting) | s |
| Leather cord: plain, braided, knotted | Knife (e), braiding by hand (s), macramé knots (s) | s / e |
| Chain: fine, medium, heavy | Draw plate (wire gauge) | w |
| Chain links: cable | Mandrel (coil and cut rings), then pliers and solder | w |
| Chain links: rope | Twisting or plaiting | w; s for plaited wire chain |
| Chain links: box, snake | No source | e |
| Torc | Forge a square or X bar, then twist | s |
| Torc ends: plain, ball, buffer, scroll | Forged or cast terminals, soldered on | s for buffer, loop and hooked ends; ball and scroll w |
| Torc ends: beast head | Cast, then chased | s (Achaemenid and Trichtingen animal heads) |
| Length: choker to long | Wire or cord length, measured | s for the lengths in cm (Necklace) |
| Pendant or amulet medallion | Casting or repoussé and chasing; bezels soldered on | s |
| Stations 3/5/7 | Soldered or strung elements along the strand | w |
| Charms: leaf, acorn, key | Lost-wax casting, then chasing | s for the technique; w for the shapes |
| Gem cut | Saw, then lap or wheel, then polish; which cuts can be made is limited by period and hardness | s |
| Metal | Crucible (alloys: brass, bronze); how it works | s |

How each metal works:
- **Gold**: malleable, no oxide, does not tarnish; fine gold is too soft, so it is alloyed (s).
- **Silver**: work-hardens and must be annealed; sterling is 92.5% (s).
- **Copper and brass** work like silver, and are used for practice pieces (s).
- **Bronze** was the commonest torc metal (s).
- **Iron and mild steel** are harder to solder (s). Steel is too hard to form cold, so it needs hot repoussé; cut-steel jewellery dates from the late 18th century (s).
- **Mithril** "could be beaten like copper, and polished like glass", and does not tarnish (s, Mithril, a fictional source).
- **Adamantine**: the sources only say it means hardness, close to "diamond" (s, Adamant). How it is worked is e: perhaps hot work only, like steel, with diamond tools.

---

## 6. A tool list for the panel (suggestion)

Each step's sub-skill follows the stages above. All suggestions are w.
1. **Crucible**: melt and alloy.
2. **Mould**: ingot, two-part or lost wax; cast charms and terminals.
3. **Hammer and anvil**: forge, planish, hammered texture, profiles.
4. **Draw plate**: wire, its gauge and profile.
5. **Mandrel**: round and size rings; coil links.
6. **Twisting** (vice and tongs): twisted bands, torcs, rope chain.
7. **Blowpipe**: solder and anneal, with borax and charcoal.
8. **Graver**: engrave and inscribe; also niello.
9. **Chasing punches**: repoussé medallions, beast heads.
10. **Lapidary saw**: open or cleave the rough.
11. **Wheel and lap** (with dop): cabochon and facets.
12. **Bow drill**: beads, holes for stringing.
13. **Setting** (burnisher or pusher): bezel and claws.
14. **Polish** (wheel, tripoli, rouge).
15. **Braiding or knotting** for cords.

The pickle and annealing could be automatic between steps.

---

## 7. Gaps the sources did not cover

1. **Chain making.** Wikipedia has no articles on loop-in-loop, box or snake chains, or on how links are made. Research further: museum and craft sources, or Theophilus's *De diversis artibus* (12th century, which describes wire drawing and cupels).
2. **Times taken.** Only modern timings were found (heat treating a ruby in 20 to 30 minutes, synthetic crystals). Work them out by hand for the game.
3. **Metal lost in working.** Only qualitative: filings recovered, filigree gold weighed in and out, sprues remelted. Diamond loses at least 50% in cutting (s); other stones are not stated. Estimate.
4. **Leather cord.** The articles cover tanning, cutting thongs and fastenings poorly; *Leather crafting* gave nothing. Simplify: a Knife step, then Braid or Knot.
5. **Hardness of peridot and onyx.** The articles did not state it. Use 6.5–7 (e).
6. **When claw settings came in.** Claws are well dated only in modern times (Tiffany, 1880s). Pre-modern setting was mainly bezels and collets (s). Decide whether claws stay as a design choice for the game.
7. **Old pickles and touchstones.** No old pickle recipe was found, and the touchstone article is missing. Low priority.
8. **Fantasy metals.** Only the mithril quote is sourced. Working rules for them are game design.
