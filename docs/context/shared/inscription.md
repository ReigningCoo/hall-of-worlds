# shared: inscription

The rules of rune magic's inscriptions ([the endgame](../endgame.md), "Rune magic"): what a row of runes says and where it breaks, what it is written in and how long that lasts, the tools and time writing and erasing take, and each rune's words for its tooltip. Not what a sentence does (no effects yet), nor knowing runes (`shared::rune`) or how they are drawn (`shared::hall`).

## Files

- `crates/shared/src/inscription.rs`: the module list and re-exports. In `inscription/`:
- `word.rs`: `Doing` (12), `Thing` (20), `Word`. `place.rs`: `Place`, `places`: the grammar. `sentence.rs`: `Sentence`.
- `mark.rs`: `Mark`, `MOST_SETS`. `reading.rs`: `read`, `Reading`, `Says`, `place_if_added`, `AREA_CELLS`. `broken.rs`: `Break`, `Why`. `address.rs`: `Address`.
- `medium.rs`: `Medium`, `Inlay`. `backing.rs`: `Backing`. `life.rs`: `Life`. `strain.rs`: `Strain`.
- `way.rs`: `Way`, `Found`, `way_to_write`. `writing_time.rs`: `rune_ms`. `erasing.rs`: `erasing_ms`, `way_to_erase`, `erasing_is_heard`.
- `row.rs`: `rune_row`. Words in `lang/en/rune.ftl`.

## Public API

A rune is its index in `hall::RUNES`.

- `read(&[Mark]) -> Result<Reading, Break>`: the whole of it. `Mark::{Rune(u8), Space, DoubleSpace}` is what is stored and sent, and may hold anything: `read` finds what is no rune.
- `Reading { says, sets }`, `Says::{Sentence, Address}`: `runes()` (in one set), `strain()`, `grown(amount)` (a power, range or duration times the square root of the sets, in whole numbers; an address never grows). `AREA_CELLS` (10).
- `Break { at, why }`: the mark where the glow dies, one past the last if a repeat ends too soon. `Why::FourthSpace` is the space that pulses in its own way.
- `Sentence::{Alone(Thing), Does { when, does, with, ending }}`: `when: None` works all the time; `is_alone()` for any single rune, which does something weaker.
- `places(&[Word])`: each word's `Place`, or the first word without one. `place_if_added(marks, rune)`: the place a rune would take if written next, for the tooltip to pick out.
- `Word::of(rune)`, `rune()`, `places()`: the three places its row has.
- `Address`: `runes()`, `is_world_gates()` (a World Gate's code, which is taken). Equal ones are a pair.
- `Medium::{Dirt, Paper, Wood, ScratchedStone, CutStone, Metal(Material)}`: `of(material)` for things. `Backing::new(medium, quality)`, `inlaid(Inlay)` (cut stone and metal only), `life()`, `holds(&Reading)` (whether empowering breaks it).
- `Life` (saved, real seconds): `age(seconds)`, `work(strain)`, `uses(strain)`, `is_over()`.
- `way_to_write(medium, items)`, `way_to_erase(medium, items)`: the quickest way with those items, and the ids of the tools it uses. `rune_ms(medium, way, percent)`: one rune's time. `erasing_ms(&Backing)`.
- `rune_row(rune, &Lang)`: its name and a line for each place, only for someone who knows it.

## Depends on

- `hall` (`RUNES`, `GateCode`), `rune` (`skill_of`, for keys), `lang`, `durability` (hardness, toughness, `best_tool`), `material`, `item`, `item_form`, `blade`, `blunt`.

## Used by

- Nothing yet: the server's inscriptions and the writing panel are the next PRs.

## Notes

- **Addresses are a secret** (owner): no page, tooltip, message or release note for players may mention them. `Why` is never put into words either.
- **An address is looked for before a sentence**, so one whose first three runes would read as a sentence is still an address.
- **Every beginning of a readable sentence can be read**, so the glow and the panel can go by it rune by rune. A first doing word is the Do until a second follows, which makes it the When.
- **An Ending needs a With or a When before it:** two doing words are always When and Do.
- **The last use may cost more life than is left**, so dirt and paper work once. "Uses" are therefore one more than the design's table where the life isn't a whole number of them, unless some time has passed.
- **No way to write in metal by hand:** the design gives no tool, as it is a craft's work (runes on loose things). Hammer and chisel do erase it.
- **There is no pen in the game:** ink is enough, as for spell scrolls. The Chisel, Awl and Graver don't say what they are made of, and count as iron.
