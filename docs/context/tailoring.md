# Tailoring: plan

The owner's plan for Tailoring (agreed 2026-12-01), child 4 of the Crafting plan, built on the Crafting foundations (`shared::stock` cloth and thread by weight; `shared::craft` blanks, drafts, options by tool step, quality; the drafts tab in `craft_panel`) as Cooking, Alchemy, Woodwork, Smithing and Leatherwork are. Research: `research-tailoring.md`. Built so far: PR 1 (`shared: fibre`, `shared: dyestuff`, raw fibre as stock, woad, weld and madder herbs, Alum Stone, Twill); PR 2 (`shared: dye`, dyes and Alum through `shared: alchemy`, blending by Pour, `armour::Dye::Blend`); PR 3 (`shared: tailoring`, the tools, processes and making; garments' own options follow in PR 3b); PR 4 (the benches); PR 5 (the server: `Ability::Tailor`, `tailoring::TailoringOrder`, the server's `connections/tailor.rs`); PR 6 (the panel: `client: tailoring`); PR 8 (tool models and the players' page `docs/tailoring.md`).

## Owner's decisions (2026-12-01)

1. **Six tools**, each a Tailoring sub-skill (Crafting → Tailoring becomes a branch): Cards (Carding; carding or combing its option), Spindle (Spinning; twice plies), Band Loom (Weaving; narrow cloth only), Vat (Dyeing: dye baths and fulling, felt), Shears (Cutting Out), Needle (Sewing: closures, decoration, lining, quilting padding).
2. **Looms:** a carried band loom weaves only narrow cloth; wide cloth (and velvet, brocade, damask) needs a Loom bench.
3. **Spinning Wheel** bench: faster and finer thread than a carried Spindle.
4. **Dyestuffs:** every source is a choice: plants already in the game (saffron crocus, turmeric, henna; walnut, elder; onion), woad, weld and madder as new herbs, and bought kermes, indigo, orchil, murex purple, oak galls, safflower and cochineal (a TODO grows or gathers them later).
5. **Dyes and mordants through Alchemy:** dyestuffs are made into **Dye** (not potions) with the alchemy apparatus, and Alum is made there from Alum Stone (the shops' Alum stays).
6. **Mixing dyes:** dyes poured together blend their colours, no chemistry.
7. **Heat:** the Vat needs heat as Cooking's Cauldron does.
8. **Leather:** cloth, felt, fur linings and padding are Tailoring's; leather garments, leather armour and brigandines Leatherwork's.
9. **Padding** by Tailoring, quilted at the Needle step (18 to 30 layers).
10. **Knitting and nålbinding later**, a fireside hobby for anyone (a TODO).
11. **Designs page:** "Designs".
12. **Potion bath:** a potion as the last Vat bath gives a weak lasting bonus (the foundations' quench rule).
13. **Raw fibre** sold by tailors; shearing and growing wait for the gathering plan.
14. **Twill** added as a weave (tartan is woven in twill).

## PRs

| # | PR | Needs | Order |
| - | -- | ----- | ----- |
| 1 | Fibres and dyestuffs as items: raw fibre (`Stock::Fibre`, `shared::fibre`) by grams and quality with each fibre's traits; woad, weld and madder herbs; bought dyestuffs (`shared::dyestuff`) and every dye source's colour and mordant; Alum Stone; `Weave::Twill`; shops, values, pictures, Give Item; wiki herb pages (built) | foundations PR 1 | first |
| 2 | Dyes through Alchemy: a Dye liquid in bottles with a whole-number colour and whether it is fixed, made from dyestuffs in Mortar and Retort; Alum from Alum Stone; mixing by Pour (colours averaged by the ml); garments' dye gains a blended colour named from the nearest of a list of names; drawn by `item_art` (built) | 1 | in order |
| 3 | Tailoring rules (`shared::tailoring` on `shared::craft`): the six tools as items, the branch's six leaves, processes fibre to cloth, fibre traits, fulling and felt, dyeing with Dye bottles and heat, making garments, waste by step, padding layers, the potion bath, run times (built) | 2, foundations | in order |
| 3b-1 | Garments' own options in designs (owner chose per option, split by tool, 2026-12-04): the picker every garment's roll goes through, `RollRequest::tailored` (the Shears': garment and cut) and `sewn` (the Needle's: closures, decoration, lining, quilting), clothes' 16 garments (built) | 3 | in order |
| 3b-2 | Underclothes' 9 garments and padding's sleeves the same way; a fur lining taking Fur leather and gold thread taking a Gold Ingot's grams in a making; the order and the server (built) | 3b-1 | in order |
| 3b-3 | The Designs tab's pickers per option (the draft writer's extra dropdowns, reusable by the other crafts' writers), the panel's fur and gold boxes (built) | 3b-2 | in order |
| 4 | Benches: Spinning Wheel, Loom, Tailor's Table on `crafting_bench`, placed in castles, towers and farmhouses, towns' virtual workshop, models | 3 | in order |
| 5 | The server: the Tailor ability, the order checked against what is carried, at a bench or in town, heat, practice, outputs | 3, 4 | in order |
| 6 | The client: the Tailoring panel on `craft_panel` (tabs Tailoring and Designs) | 5 | in order |
| 7 | Tool models and the players' wiki page on Tailoring (built as PR 8) | 3 | independent after 3 |

## Built in PR 1

- `shared::fibre`: the fourteen raw fibres (sheep's wool, llama and alpaca fleece, mohair, cashmere, angora, camel, yak and horse hair, flax, hemp, ramie, cotton, silk cocoons), each with its animal (`livestock` key), the thread it spins into, how readily it spins, weaves and dyes (`Ease`), whether it fulls and felts, how often shops have it and its price.
- Raw fibre is stock (`Stock::Fibre`, `ItemKind::Fibre`): pieces by grams with quality, its material the thread it spins into, its fibre by key in `StockForm::source`, named for the fibre ("Sheep's Wool"); 500 g pieces, fluffy and bulky. Tailors sell it.
- `shared::dyestuff`: bought dyestuffs (`ItemKind::Dyestuff`, counted, stacking by dyestuff, no quality) and `Dyeing` (a colour and a `Mordant`: none, alum or iron) for them and for the dye plants (`PLANT_DYES`); `Dyeing::of(item)`. Alum Stone (`ItemKind::AlumStone`, 200 g, counted). Herbalists sell Alum Stone and dyestuffs, tailors dyestuffs.
- Woad, weld and madder in `herb/herbs.ron` (98 herbs) with cooking rows (inedible or medicinal only, colouring); their wiki pages.
- `clothing::Weave::Twill` (115% weight): tartan only in wool twill, kilts and trews nearly always twill; "Twill" named on cloth and garments except tartan ones; shop and Give Item cloth sometimes twill.
- Pictures (`client: item_art`): fibre as tufts (cocoons as ovals), dyestuffs by colour, Alum Stone a rough lump. Protocol 219.
- Claude's first guesses for the owner to tune: every price, how often shops have each fibre and dyestuff, the colours, the herbs' effects, biomes and looks, fibre piece sizes.

## Built in PR 2

- `shared::dye`: `Tint` (a colour and fixed), named from the nearest of 24 dyers' colours (`colour_name`), blended by the ml (`Tint::blend`); `Liquid::Dye` in bottles, vessels and casks (Give Item rolls one), worth 12 copper a litre.
- Alchemy (`shared::alchemy`): dyestuffs ground in the Mortar with a bottle of water (a Grind), then a Retort's water extracts them: a bottle a 100 ml, up to 2 a dyestuff, the colours averaged; Alum as the Retort's solid fixes it; only waters, a Pelican purifies it, an Alembic, Cupel or Filter refuses it; Common, raised by Pelicans and a bench. Alum Stone with water in a Retort, then an Alembic, leaves 2 Alum (the leatherworkers' `ItemKind::Alum`). Every potion result unchanged.
- The Pour rule blends dye into dye.
- `armour::Dye::Blend(Rgb)` (last, saved by name; old saves load), named by `colour_name`, drawn in its colour by `item_art`'s `dye_colour` everywhere a dye is drawn.
- The panel takes dyestuffs and a water bottle in the Mortar, Alum and Alum Stone in the Retort, and names the Dye it makes; the server fills the bottles and gives the Alum. Protocol 220. Players' page: `docs/alchemy.md`'s Dyes.
- Claude's choices for the owner: the Cupel left out of making Alum (leached raw); every amount and colour name; an unfixed dye poured into a fixed one makes the whole unfixed; dye formulas can't be written in the Codex yet.

## Built in PR 3

- `shared::tailoring`: the six tools as items (`ItemKind::{Cards, Spindle, BandLoom, Vat, Shears, Needle}`, sold by tailors), each with its sub-skill: `crafting/tailoring` is now a branch (Carding, Spinning, Weaving, Dyeing, Cutting Out, Sewing), old saves' Tailoring practice kept on its path.
- Processes along a row of steps with no design: raw fibre carded or combed (combing leaves 25% tow, which spins only coarse), spun into singles graded Coarse, Medium or Fine by Spinning, the fibre and combing, plied by a second Spindle; thread woven on the Band Loom into a narrow band, plain or twill, striped, checked or tartan (wool twill) from two thread colours, lawn (fine linen) or net; the heated Vat dyeing fibre, thread or cloth with Dye bottles (a ml per 2 g; an unfixed dye a quality step poorer), or with water felting loose wool into Felt or fulling wool cloth. What was done is kept on the stock (`StockForm::textile`), named ("Crimson Tartan Wool Twill Band", "Fine Plied Linen Thread").
- Makings from a design: cut out with the Shears and sewn with the Needle and thread (about 2% of the garment), 15% offcuts back as a smaller piece; clothes, underclothes, surcoats, tabards, cloaks and padding (quilted 18 to 30 layers by Sewing); narrow bands only for belts and neckwear; a Vat after dyes the garment, or bathes it in a potion as the last step (the foundations' weak lasting bonus). The garment takes its cloth's weave, pattern and colours.
- Harder steps: a step the fibre takes hard (its `Ease`) halves the chance once more while that step's sub-skill is low. Run times by tool, shorter with skill.
- Plan change: the brief's full option table (the Shears deciding the garment and its cut, the Needle closures, decoration, lining, stays, quilting, fur lining and gold thread) needs a design to ask each garment's own options, as footwear's were added for Leatherwork; that is PR 3b. For now the Shears decide padding's style and construction, the Vat dye, the Needle finish, and a garment's own cut is rolled.
- Claude's first guesses for the owner to tune: wastes, dye per gram, grade sums, times, layers, tool weights.


## Built in PR 4

- `shared::crafting_bench`: three wooden benches, `Craft::{SpinningWheel, Loom, TailorTable}` at the end of the enum. The Spinning Wheel (1 × 1) has its own wheel, not an item: a Spindle's step there takes a third of the time (`tailoring::WHEEL_SPEED`, `Tool::seconds_at`, `run_seconds(.., wheel)`) and spins a grade finer (`Process::wheel`); places for Cards and a Spindle. The Loom (1 × 2) has its own broad loom and no tools: at one (`Process::loom`) cloth comes out wide and velvet, brocade and damask can be woven. The Tailor's Table (1 × 2) holds the Shears, Needle and Vat, and stores up to 8 pieces of cloth, thread or work pieces (`Craft::stores`).
- Placed in castles, forts, towers and farms (`spinning_wheel_percent`, `loom_percent`, `tailor_table_percent`), starting with Cards and mostly a Spindle, or the Shears and a Needle and half the time a Vat; a Loom with nothing.
- Towns give a virtual tailor's workshop (`town_tailor`, `town_tailor_tools`): all three benches, every tool at Common, none to take, for the server (PR 5).
- Models (`client: dungeon_map`): the Spinning Wheel's stock, great wheel, flyer, distaff and treadle; the Loom's frame, warp beam, warp and woven cloth, heddles, beater and treadles; the Tailor's Table's bolt of cloth, folded cloth and measuring stick. The tools on them show once they have models (PR 7).
- Plan changes: every town gives the virtual workshop, as Leatherwork's do, not only towns with a Tailor (towns' buildings aren't known to both sides by the poi alone). The finer thread is now the Spinning Wheel's alone, not any bench's.
- Claude's first guesses for the owner to tune: every percent, what benches start with, the wheel's speed.

## Built in PR 5

- `Ability::Tailor` (given to everyone for now, as the other crafts), `ClientMessage::Tailor(TailoringOrder)`, `Landed::Tailor { made: Tailored, left }`. Protocol 221.
- The order (`shared::tailoring`'s `order.rs`, `shop.rs`, `check.rs`): `TailorJob::Process` (fibre, thread or cloth along a row of steps, with Dye bottles or a bottle of water for a Vat) or `TailorJob::Make` (a design from carried cloth and thread, Dye bottles or a potion after). `Inventory::check_tailoring` checks it against what is carried and where: tools on the Spinning Wheel, Loom or Tailor's Table faced before carried ones, else a town's virtual workshop (every tool at Common, the Loom's wide cloth and the Spinning Wheel's finer, quicker spinning); the Vat heated by a lit fire faced, a lit campfire within 2 cells of a bench, or a town's hearth.
- The server (`connections/tailor.rs`, `tailor/`): run times by step and sub-skill (a Spindle quicker at a Spinning Wheel), a process's pieces used up and the fibre, thread or cloth made by grams (with tow from combing), a making's cloth cut by its share and offcuts (the rest kept as a smaller piece) and the thread by grams, the item made from the design and its offcuts given; bottles of Dye, water and a potion back empty; a failure uses everything up; practice for each step's sub-skill; sub-skills learned on first carrying each tool. `fire_faced.rs` now holds Woodwork's lit-fire check too.
- Claude's choices for the owner to check: every input carried (the Tailor's Table's stored cloth and thread not yet usable); dye named by stack and count, every bottle named emptied; a campfire within 2 cells heating a bench's Vat (a hearth or fireplace there doesn't); towns' workshops counting as Loom and Spinning Wheel.

## Built in PR 6

- `client: tailoring`: the Tailoring panel the Tailor ability opens, on `craft_panel` as the Leatherwork panel: tabs Tailoring and Designs; the six tools along the top (pale until their sub-skills are known, red when not to hand, else the quality used), dragged or clicked into one row; boxes taking carried fibre, thread, cloth, Dye, a bottle of water or a potion; with no design a process, the Cards' carding or combing and the loom's weave, pattern and cloth chosen under the steps; with a design from Designs (`recipe::Craft::Tailoring`, protocol 222) cutting and sewing it; the workshop found as the server finds it (Spinning Wheel, Loom, Tailor's Table, a town's, carried tools; the Vat's heat); the product at its least quality with its chance and the beyond-skill note; running washed out with the fill. `client.tailoring` for the debug API.
- Claude's choices for the owner to check: Dye named by stacks and trimmed to the bottles the bath needs (each emptied); tools drawn with icons until PR 7's models; Use on an empty row lays out the Shears and Needle; chance shown over 100% when the sums give it, as the other panels.
- Checked in the game (a town, by the debug API): a design written and used, a dyed Kirtle shown with its chance and run (failed its roll at 0% skill); hemp spun into Common Hemp Thread at 80% skills, shown after the last step.

## Built in PR 8 (planned as 7)

- `client: item_art`'s `tool/tailoring.rs`: models of the six tools (Cards, Spindle, Band Loom, Vat, Shears, Needle) with black outlines, as item pictures and on the Spinning Wheel and Tailor's Table (`dungeon_map`'s `bench_tools` no longer skips them; the small ones lie flat, the Vat stands). The Tailoring panel draws the tools' pictures instead of icons.
- No work-piece pictures were needed: PR 3 made processes' outputs stock (drawn as stock) and makings go straight to the garment.
- The players' page `docs/tailoring.md` (tools, benches, fibre, steps, weaving, dyeing, designs as they are now, making, garments, finishing), linked from Gameplay, Clothing, Underclothing and Alchemy's Dyes. No item pictures, as the other craft pages.
- Claude's choices for the owner to check: the tools' looks (spring shears, a drop spindle, a rigid-heddle band loom, a copper vat of indigo on legs).
