# Plan: realistic four-legged animals

Four-legged animals' models as one continuous, smooth body with believable anatomy, each recognisable as its kind, in 6 PRs. The owner's decisions (2026-12-21): the whole four-legged body; animals smooth-shaded while people and items stay faceted for now.

## Scope

- **In:** every `Plan::Fourfoot` animal that doesn't sprawl, with its sexes, young, juveniles and castrates, and the centaur's horse half (drawn by the same code).
- **Out:** crocodile, giant lizard, tortoise, birds, insects, snakes, fish, people and beast peoples: exactly the triangles they had.
- Drawing only: `shared::body`'s figures don't change in PRs 1 to 4, so hit places, reach and collision don't either. PRs 5 and 6 may adjust `Fourfoot` figures, which feed both.

## PRs

| PR | What | Needs |
| --- | --- | --- |
| 1 | **One smooth skin** (built): trunk, neck, head, upper legs and their muscles blended into one surface; smooth shading; legs flowing out of the rump and shoulder | |
| 2 | **Trunk:** rounded rump and tail root, humps growing out of the back, dewlap, udder and fleece blended in, tack still fitting | 1 |
| 3 | **Legs and feet:** oval sections, real hocks and knees, cloven or single hooves by animal, paws with toes | 1 |
| 4 | **Heads:** eyes, nostrils, mouth line, cheeks and brow, cupped ears | 1 |
| 5 | **Livestock, animal by animal:** proportions tuned against references, young and sexes too | 2–4 |
| 6 | **Wild animals, animal by animal:** the same | 2–4 |

## How a skin is made (`item_art/body/skin/`)

1. `skin.rs` describes the body as **solids**: functions that say how far a point is outside them. The trunk and head go through the layout's own rings (`ringed.rs`), the neck and leg muscles are chains of oval tubes between sections (`solid.rs`, `muscles.rs`): a chain's tubes meet without swelling where they join, where separate tubes would bulge. Everything is worked out from the `Layout`, so the young, sexes and bodies between two need no figures of their own.
2. `blend.rs` joins them, rounding each join over a given distance (its `soft`) rather than leaving a crease.
3. `grid.rs` and `surface.rs` find where that shape's surface is and cover it in triangles ("surface nets"), with each corner's way out taken from the solids themselves. Only the left half is worked out; the right is its mirror, so solids are given for the **left side only**.
4. `animal.rs` adds what is too thin for the grid as lofts that start inside the skin: shanks and feet (`shank.rs`), ears, tail; and what later PRs will blend in (humps, dewlap, udder, fleece).

**Bending:** a point moves with the bone whose flesh it is in or nearest outside (`model/weights/flesh.rs`), not the nearest bone line as on other bodies: a barrel is so much thicker than a leg that its belly is nearer the thigh's bone than the spine, and a swinging leg would drag it along.

**Tack** (`tack.rs`) goes round the trunk's rings, then out until it clears the skin (`skin::Skin::clear_of`); not yet out of fleece or round humps (PR 2). Check the sheets' tack rows after making a body fuller.

`Shaped` (`shaped.rs`) carries triangles with their normals through markings, pictures and models. A piece with no normals is faceted, as everything but animals is. Add to it with `add_smooth` (shaded across edges, but for sharp ones) or `add_hard` (hooves, horns).

To add a muscle or any other lump: `blend.add(Solid::chain(&[...]), soft)` in `muscles.rs` or a file beside it. To check it, take sheets.

## Taking sheets

An ignored test draws every animal in scope: a picture an animal, a row for each sex and stage that looks different one with markings and two in tack, seen from the side, front, rear, three-quarters behind and in front, then at three moments of a walk. It draws the game's own meshes itself, so it needs no window:

`HOW_DEBUG_SHEETS=<folder> cargo test -p client --lib --features debug-api draw_animal_sheets -- --ignored`

`HOW_DEBUG_SHEETS_ONLY=Pig,Cattle` draws only those. Beside the pictures, `numbers.txt` has each model's triangles and time to build, and `others.txt` a number for every other body's meshes: compare it with the last to see that nothing out of scope changed. Code: `item_art/tests/animal_sheets/`.
