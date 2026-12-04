# Research: tailoring

Tailoring is the craft of cloth and what is sewn from it: preparing fibre, spinning it into thread, weaving cloth, fulling and dyeing it, and cutting and sewing garments, padding and bags. It is built like Cooking and Alchemy on the Crafting foundations (`shared::stock`, `shared::craft`, the drafts tab of `craft_panel`). Sources: 80 Wikipedia articles on the processes (fibres, spinning, weaving, finishing, dyeing, sewing), 2,048 facts with quotes, every quote checked against its article (none failed). The clothing itself is already in the game (`shared::clothing`, `shared::underclothes`, padding in `shared::armour`), so this research is about **how** things are made, not what.

## Owner's decisions (2026-12-01)

1. **Tools merged:** Cards and Combs are one tool (Cards, carding or combing as its option); fulling is done in the Vat. Six tools: Cards, Spindle, Loom, Vat, Shears, Needle.
2. **Looms kept separate:** a carried band loom weaves only narrow cloth; wide cloth needs a Loom bench.
3. **Spinning Wheel** bench: faster and finer than a carried Spindle.
4. **Dyestuffs:** every source listed is a choice (existing plants, woad, weld and madder as new herbs, and bought ones); a TODO for growing the plants that are only bought.
5. **Mordants and dyes through Alchemy:** Alum is made with the alchemy apparatus, and dyestuffs are made into **dyes** with them too: the product is a dye, not a potion.
6. **Mixing dyes:** dye items can be mixed together for more colours, kept simple (no chemistry: colours blend).
7. **Heat:** the Vat needs heat as Cooking's Cauldron does.
8. **Leather:** cloth, felt and fur linings to Tailoring; leather garments to Leatherwork.
9. **Padding** by Tailoring, quilted at the Needle step.
10. **Knitting and nålbinding later:** a hobby anyone does round a fire, not a crafting table's work.
11. **Designs page:** "Designs".
12. **Potion bath:** a potion as the last Vat bath gives a weak lasting bonus.
13. **Raw fibre** sold by tailors; shearing and growing wait for the gathering plan.
14. **Twill** added as a weave.

## Questions for the owner (answered above)

1. **Tools:** eight tools, each with its own Tailoring sub-skill: Cards, Combs, Spindle, Loom, Fulling Tub, Vat, Shears and Needle (below). Is that the right set, or should Cards and Combs be one tool, and Fulling go into the Vat?
2. **Looms:** a carried **band loom** (inkle or tablet) weaves only narrow cloth (belts, bands, trims, straps), and wide cloth needs a **Loom bench**. Or should a carried loom weave anything, only slower and poorer?
3. **Spinning:** a Spindle is carried and works anywhere. A **Spinning Wheel** bench spins much faster (the sources say ten times) and allows finer thread. Is that fine?
4. **Dyestuffs:** use the plants the game already has where they dyed (saffron, turmeric, henna, walnut hulls, onion skins, elder), add **woad, weld and madder** as herbs (each with four effects like the rest), and sell **kermes, indigo, orchil and murex purple** as bought dyestuff items. Or keep it smaller?
5. **Mordants:** a new **Alum** item (sold by herbalists), plus Ash (already in the game) for lye. Iron for blacks and greys comes from a scrap of iron ingot. Some dyes need none (woad, indigo, orchil, safflower). Is that fine?
6. **Colours:** dyes give the game's existing nine `Dye` colours. Green, purple and black come from dyeing twice (blue then yellow is green; red then blue is purple; blue, red and yellow is black). Galls with iron also give black. Is that fine, or should there be more colours?
7. **Heat:** the Vat needs heat, as Cooking's Cauldron does (a hearth, a campfire, a town). Is that fine?
8. **Leather:** cloth, felt and fur linings go to Tailoring; leather garments (jerkins, buff coats, leather gloves and hats) to Leatherwork, which has its own needle and awl. Is that fine? (The Leatherwork chat is asking the same.)
9. **Padding:** gambesons, arming caps, padded gloves and chausses are made by Tailoring: 18 to 30 layers of cloth quilted at the Needle step, the stitching (`Quilting`) chosen there. Is that fine?
10. **Knitting and nålbinding:** leave them for later, or add Knitting Needles now (socks, caps, gloves)?
11. **Designs page:** call it **Patterns**, the tailor's own word ("a template from which garment parts are traced onto fabric before cutting"). Smithing may also want "Patterns": it could use "Designs".
12. **Potion bonus:** the foundations give a potion quench a weak lasting bonus. For cloth, the last Vat step takes a potion as its bath: the garment keeps a weak share of the potion's strongest effect and counts as magic. Is that fine?
13. **Raw fibre:** tailors sell raw fibre (wool fleece, flax, hemp, cotton, silk cocoons, goat and rabbit hair) as well as thread and cloth, so all of the work can be done from the start. Shearing and growing fibre plants wait for the gathering plan. Is that fine?
14. **Twill:** the clothing's `Weave` has plain, velvet, brocade and damask. Add **Twill**, the second commonest weave and the weave of tartan, serge and gabardine?

## What the sources agree on

- **Order of work:** fibre is cleaned and prepared, spun into thread, woven into cloth, finished (wool fulled and napped), dyed (as fibre, thread or cloth), then cut and sewn. Dyeing can come at any stage before sewing: thread is dyed to weave stripes, checks and tartan.
- **Woollen and worsted:** carded short fibre gives a soft, warm woollen yarn; combed long fibre lying parallel gives a smooth, strong worsted. Flax is combed through a hackle, which leaves the short tow behind.
- **Spinning was the bottleneck:** "at least five spinners" supplied one weaver. The spinning wheel came to Europe about 1350 and raised output more than ten times. Plying (twisting two or more threads together) makes stronger thread.
- **Looms:** warp-weighted and two-beam looms for wide cloth; backstrap, inkle and tablet looms for narrow bands. Plain weave needs two sheds; twill three or more harnesses; velvet a special loom weaving two layers; brocade and damask a draw loom with two workers.
- **Finishing wool:** fulling (pounding in water with urine or fuller's earth) shrinks and thickens cloth; teasels raise a nap, and shears trim it.
- **Dyeing:** Europe's three staple dyes were woad (blue), weld (yellow) and madder (red). Kermes gave crimson, murex purple was the rarest. Mordants (chiefly alum, also iron and tannin) fix dyes and change their hue; madder with iron gives purple. Some dyes need no mordant. Dye baths simmered for hours to days.
- **Sewing:** needle, thread, shears, chalk and an iron. Tailors drafted their own patterns and aimed to use as little cloth as possible. Cutting was the most respected job; sewing ranked below it. A master tailor took about 40 hours over a suit.

## Fibres

| Fibre | Source in the game | Preparation | Spins | Weaves | Dyes | Notes |
| ----- | ------------------ | ----------- | ----- | ------ | ---- | ----- |
| Wool | `livestock` Wool and Fleece (sheep) | washed, carded or combed | easily | easily; fulls and felts | well (with a mordant) | carded woollen soft and warm; combed worsted smooth and strong |
| Linen (flax) | none yet: sold | retted, scutched, hackled | well (long fibre) | "harder to weave" than cotton | less readily | lawn is the finest; up to 6.8 kg flax scutched a day by hand |
| Hemp | none yet: sold | retted, scutched, hackled | coarse | coarse cloth, sacking, rope | poorly | about 1 t fibre from 3 to 4 t of retted straw |
| Ramie | none yet: sold | degummed (up to 25% lost) | "hard to spin because brittle" | hairy yarn complicates weaving | well | cool open cloth for warm lands |
| Cotton | none yet: sold | ginned (seeds pulled out), carded | short staple, needs skill | easily | well | one man and one woman cleaned 13 kg a day on an Indian roller gin |
| Silk | `livestock` Cocoons (silkworm) | reeled in hot water, or the waste carded | reeled filament needs no spinning | finest; velvet, brocade, damask, satin | well (wild silk harder) | about 2,500 cocoons to 450 g of raw silk; ~40 h to reel 0.5 kg by hand |
| Mohair, cashmere | `livestock` goats (combed) | combed | well | well | "exceptionally well" | goat 5 to 7.5 kg mohair a year |
| Angora | `livestock` AngoraWool (rabbit) | plucked or shorn | blended with wool (not elastic) | well | well | fine, 12 to 16 µm |
| Hair (camel, yak, horse) | `livestock` notes | combed | coarse | haircloth, stuffing | poorly | horsehair stuffs padding |

## Tools and sub-skills

Proposed: Tailoring becomes a branch of the skill tree's Crafting, with one leaf per tool (as Cooking and Alchemy), each learned the first time its tool is carried. Times are game times, chosen to sit beside Cooking's (10 to 40 s a step, less ∛ of the sub-skill).

| Tool | Sub-skill | Takes | Gives | Decides | Time | Sources |
| ---- | --------- | ----- | ----- | ------- | ---- | ------- |
| Cards | Carding | raw fibre (wool, cotton, short waste) | carded roving (a work piece) | woollen yarn | ~10 s | hand cards 5 × 5 to 10 × 20 cm paddles of wire pins |
| Combs | Combing | raw fibre (wool, flax, hemp, goat hair) | combed top, ~25% left as tow or noil | worsted or line yarn; finer thread allowed | ~15 s | heated long-tooth wool combs; flax hackle of steel pins in five grades |
| Spindle | Spinning | roving or top; reeled silk | Thread (`stock`) | thickness (fine, medium, coarse) by skill; a second Spindle step plies | ~30 s (wheel ~10 s) | whorl of stone, wood or clay; distaff holds the fibre |
| Loom | Weaving | thread (warp and weft, one or more colours) | Cloth (`stock`) | weave (plain, twill; velvet, brocade, damask on a bench, silk only, high skill); pattern from the colours given (two: stripes, three or more: checks or tartan); lawn and net | ~60 s | warp-weighted, backstrap, inkle, tablet, draw looms |
| Fulling Tub | Fulling | woollen cloth or loose wool, water, Ash or urine | fulled cloth (denser, warmer, a quality step) or Felt | felt for caps, hats, boots, linings | ~30 s | cloth trodden in urine tubs; stocks lifted by a water wheel |
| Vat | Dyeing | fibre, thread or cloth, a dyestuff, a mordant, water; heat | the same, dyed | colour (`Dye`); a second Vat step overdyes; a potion bath gives a weak bonus | ~30 s | dye baths "simmer for days or even weeks"; kermes 45 min at 60 to 80 °C |
| Shears | Cutting | cloth (one or two), a pattern (draft) | cut pieces (a blank) | garment and its cut: length, sleeves, neck, fullness, front; ~15% of the cloth left as offcuts | ~10 s | "use minimal fabric"; cutting the most respected job |
| Needle | Sewing | cut pieces, thread, a lining or padding cloth, trim | the garment, bag or padding | closure and fastening, decoration (embroidery, trim colour as the second colour), lining, quilting and layers, stays | ~40 s | needle, thimble; gambeson 18 to 30 layers; beeswax smooths thread |

Leaves: Carding, Combing, Spinning, Weaving, Fulling, Dyeing, Cutting (named **Cutting Out**, as Cooking already has Cutting), Sewing.

## Benches

| Bench | Length | Holds | Where | Notes |
| ----- | ------ | ----- | ----- | ----- |
| Spinning Wheel | 1 | the wheel itself; places for Cards, Combs and a Spindle | farmhouses, castles, towers | spins ~3 × faster than a spindle in game (10 × in the sources), finer thread allowed |
| Loom | 2 | the broad loom itself; places for a shuttle-sized tool set (Spindle, Shears) | castles, towers, farmhouses | wide cloth, and velvet, brocade and damask (draw loom) |
| Tailor's Table | 2 | Shears, Needle, Vat, Fulling Tub; storage for cloth and work pieces | castles, towers | 10% purer work, as every bench |

Towns with a Tailor shop give a virtual tailor's workshop (a Spinning Wheel, a Loom and a Tailor's Table, always there, nothing to take), as towns give a virtual hearth. Weaving wide cloth anywhere else needs a real Loom bench.

## Processes and blanks

Following the foundations, each process ends in an item the next starts from:

1. **Thread:** fibre → Cards or Combs → Spindle (→ Spindle again to ply) → Thread. Silk: cocoons → Vat (hot water) → Spindle (reeling and throwing).
2. **Cloth:** thread → (Vat to dye the thread) → Loom → (Fulling Tub for wool) → (Vat to dye the cloth) → Cloth. Felt: loose wool → Fulling Tub → Felt.
3. **Garment:** cloth + a pattern → Shears → cut pieces (the blank) → Needle (+ thread, + lining or padding) → (Vat with a potion) → the garment.

```
[Combs: wool]  → [Spindle] → [Spindle (ply)]          → worsted thread
[thread: red, black] → [Loom (twill)] → [Fulling Tub]  → red and black tartan cloth
[Shears: tartan cloth, pattern "Kilt"] → [Needle: thread] → Kilt
```

## Which step decides which option

The pattern (draft) holds the garment's kind, size and every option of its grid (`clothing::allowed`, `underclothes::allowed`, armour padding's). Each option is realised by one step; the pattern can be drafted by anyone, and skill counts when it is used.

| Option | Decided by |
| ------ | ---------- |
| Material (fibre) | the fibre the cloth was spun from |
| Weave, pattern, lawn, net | the Loom (weave as drafted, pattern from the thread colours given) |
| Dye, second colour | the Vat (the cloth's colour; the trim or second cloth's colour at the Needle) |
| Garment, length, cut, sleeves, neck, fullness, front | the Shears |
| Closure, fastening, decoration, lining, stays, quilting | the Needle |
| Fur lining, gold thread (Rare and better) | the Needle, given the fur or metal thread |

## Dyes

| Dyestuff | Colour | Mordant | In the game | Sources |
| -------- | ------ | ------- | ----------- | ------- |
| Woad (leaves) | Blue | none (fermented vat) | new herb | "three staple dyes of Europe: woad blue, weld yellow, madder red" |
| Indigo | Blue (deeper) | none | bought | Indigofera leaves |
| Weld | Yellow | alum | new herb | "cut before fruits develop much, else pigment diminishes" |
| Saffron | Yellow | alum | herb (saffron crocus) | 150,000 flowers a kg: dear |
| Safflower | Yellow or red | none | bought | "no mordant required" |
| Turmeric | Yellow | none | herb | monks' robes |
| Madder (roots) | Red; with iron, purple | alum | new herb | roots after two years; Turkey red |
| Kermes | Red (crimson) | alum | bought | 50,000 to 60,000 insects a kg |
| Henna | Red-brown | none | herb | |
| Orchil (lichen) | Purple | none | bought | dyes wool and silk without mordant |
| Murex purple | Purple (best) | none | bought, very dear | 12,000 snails for 1.4 g, a garment's trim |
| Walnut hulls | Brown | none | fruit (walnut) | |
| Onion skins | Yellow-brown | alum | vegetable (onion) | |
| Oak galls with iron | Black | iron | bought (galls) | iron gall: tannin and iron |

## Quantities

- **Thread to cloth:** cloth weighs about what its thread did, less ~5% loom waste (thrums).
- **Cloth to garment:** a garment takes its weight in cloth plus ~15% offcuts, and about 2% of its weight in sewing thread. Offcuts stay a smaller piece of cloth (foundations: partly used by weight).
- **Combing loss:** ~25% of the fibre is left as tow or noil, itself carded into coarse thread.
- **Padding:** 18 to 30 layers of linen, cotton or wool, or stuffing of scrap cloth or horsehair.
- **Thread thickness:** sewing thread is tex 25 to 30 (25 to 30 g a kilometre), buttonhole and heavy work tex 40 to 100.

## Quality

What the sources say makes cloth better, for the shared quality sums (least material quality, steps × ∛ sub-skills, bench, tools, luck):

- Finer fibre (angora, fine wool, silk) and the fibre's own quality.
- Combed over carded; plied over single; fine over coarse thread (slower, and only with skill).
- Fulled wool; a mordant used where the dye wants one (without one the colour is a quality step poorer).
- Ramie and cotton harder to spin, linen harder to weave: those steps count as harder (a lower chance at low skill).
- Tartan's "total border" and damask were the hardest weaves: velvet, brocade and damask need high Weaving.

## Left out

- **Machines:** gins, carding machines, power looms, Jacquard looms, sewing machines (all after 1700).
- **Growing and gathering:** retting, scutching, shearing and sericulture wait for the gathering plan (owner's decision for the foundations: shops first). The raw fibre sold is already retted and scutched.
- **Rope and nets:** a ropewalk and netting could follow later (nets and lassos exist as ranged weapons).
- **Tapestry, carpets and embroidery pictures:** too slow and too large for a carried craft; embroidery stays a decoration.
- **Bleaching:** white is a dye in the game; bleaching in the sun and with lye could replace it later.
- **Urine and fuller's earth:** urine (lant) was the fuller's and dyer's ammonia; Ash stands in for it.
