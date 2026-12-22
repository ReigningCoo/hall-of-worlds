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
| 2 | **Trunk** (built): rounded rump and tail root, humps growing out of the back, dewlap, udder and fleece blended in, tack still fitting; a triangle budget for every skin | 1 |
| 3 | **Legs and feet** (built): oval sections, real hocks and knees, cloven or single hooves by animal, paws with toes | 1 |
| 4 | **Heads:** eyes, nostrils, mouth line, cheeks and brow, cupped ears | 1 |
| 5 | **Livestock, animal by animal:** proportions tuned against references, young and sexes too | 2–4 |
| 6 | **Wild animals, animal by animal:** the same | 2–4 |

## How a skin is made (`item_art/body/skin/`)

1. `skin.rs` describes the body as **solids**: functions that say how far a point is outside them. The trunk and head go through the layout's own rings (`ringed.rs`), the neck, leg muscles, tail root, dewlap, udder and high shoulders are chains of oval tubes between sections (`solid.rs`, `muscles.rs`, `rump.rs`, `hanging.rs`, `hump.rs`): a chain's tubes meet without swelling where they join, where separate tubes would bulge. A camel's humps are oval balls sunk in the back. The rump rounds off from half way between the trunk's second and third rings, so it isn't flat behind. A fleece is not a shell on the trunk but the trunk itself grown by its thickness, with bent rows of locks (`Ringed::outside`). Everything is worked out from the `Layout`, so the young, sexes and bodies between two need no figures of their own.
2. `blend.rs` joins them, rounding each join over a given distance (its `soft`) rather than leaving a crease.
3. `grid.rs` takes a rough look at how much surface there is and picks the size of its cubes so every animal's skin takes about the same triangles (`CROSSED`), within three times what its tubes took before PR 1. A part thinner than a cube is pinched through: draw it as a loft of its own that starts on the skin, as `shank.rs` does (`SHANK_FROM`). `grid.rs` and `surface.rs` then find where that shape's surface is and cover it in triangles ("surface nets"), with each corner's way out taken from the solids themselves. Only the left half is worked out; the right is its mirror, so solids are given for the **left side only**.
4. `animal.rs` adds what is too thin for the grid as lofts that start inside the skin: shanks and feet (`shank.rs`), ears, the tail from its root on, teats. The tail's root is high on the round of the rump (`tail_path`), which its bones and hair follow.

**Bending:** a point moves with the bone whose flesh it is in or nearest outside (`model/weights/flesh.rs`), not the nearest bone line as on other bodies: a barrel is so much thicker than a leg that its belly is nearer the thigh's bone than the spine, and a swinging leg would drag it along. Humps, wool and udder count as trunk (`Skin::of_trunk`).

**Time:** a release build makes a model in about 7 ms (8 on average, a tiger with its stripes 16; PR 1's took 40), measured on a busy machine. Most of it is asking how far points are outside the solids, so ask rarely: `grid.rs` only looks closely at blocks near the skin, and `Weigher` remembers each point, as a model's pieces, outline and skin share them.

**Legs** (`shank.rs`, `shank/`): the skin ends just above the hock and the knee (`muscles.rs`: `GASKIN`, `FOREARM`), tapering inside the shank, a loft of oval rings (`sections.rs`, from the measured horse and dog) from there to the foot. The shank's first rings are cast onto the skin and shaded with the skin's own ways out (`ring.rs`), so no ring shows where they meet; change a muscle there and the shank follows. A leg thinner than the skin's cubes (rabbits', hares', some young) gets a core up through the arm (`sections::core`). A ring's front and back are given apart, which is what makes a point of hock behind and a flat knee in front. Feet by `Feet` and `Toes`: `hoof.rs` (single, or cloven with dewclaws, hard-edged), `paw.rs` (four toes, a bear five, or a camel's and llama's two pads). `Parts::toes` in `shared::body` says which hoof an animal has; it is for models only.

**Tack** (`tack.rs`) goes round the trunk's rings, then out until it clears the skin (`skin::Skin::clear_of`), fleece and humps too, by a little more the longer the animal, as the skin's flat triangles reach out of its true shape in hollows. A saddle's seat (`tack/seat.rs`) goes between two humps and behind high shoulders. Check the sheets' tack rows after making a body fuller.

`Shaped` (`shaped.rs`) carries triangles with their normals through markings, pictures and models. A piece with no normals is faceted, as everything but animals is. Add to it with `add_smooth` (shaded across edges, but for sharp ones) or `add_hard` (hooves, horns).

To add a muscle or any other lump: `blend.add(Solid::chain(&[...]), soft)` in `muscles.rs` or a file beside it. To check it, take sheets.

## Taking sheets

An ignored test draws every animal in scope: a picture an animal, a row for each sex and stage that looks different one with markings and each piece of tack it may wear, seen from the side, front, rear, three-quarters behind and in front, then at three moments of a walk. It draws the game's own meshes itself, so it needs no window:

`HOW_DEBUG_SHEETS=<folder> cargo test -p client --lib --features debug-api draw_animal_sheets -- --ignored`

`HOW_DEBUG_SHEETS_ONLY=Pig,Cattle` draws only those. `HOW_DEBUG_SHEETS_LEGS=true` draws the legs close up instead. Beside the pictures, `numbers.txt` has each model's triangles and time to build, and `others.txt` a number for every other body's meshes: compare it with the last to see that nothing out of scope changed. Code: `item_art/tests/animal_sheets/`.
