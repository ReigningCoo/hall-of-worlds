# Plan: realistic four-legged animals

Four-legged animals' models as one continuous, smooth body with believable anatomy, each recognisable as its kind, in 7 PRs. The owner's decisions (2026-12-21): the whole four-legged body; animals smooth-shaded while people and items stay faceted for now. Collars and panniers (PR 4) were added on 2026-12-22: a collar round the neck near the trunk, square to it; a Pack Belt become Panniers, baskets rather than a thin belt.

## Scope

- **In:** every `Plan::Fourfoot` animal that doesn't sprawl, with its sexes, young, juveniles and castrates, and the centaur's horse half (drawn by the same code).
- **Out:** crocodile, giant lizard, tortoise, birds, insects, snakes, fish, people and beast peoples: exactly the triangles they had.
- Drawing only: `shared::body`'s figures don't change in PRs 1 to 5, so hit places, reach and collision don't either. PRs 6 and 7 may adjust `Fourfoot` figures, which feed both.

## PRs

| PR | What | Needs |
| --- | --- | --- |
| 1 | **One smooth skin** (built): trunk, neck, head, upper legs and their muscles blended into one surface; smooth shading; legs flowing out of the rump and shoulder | |
| 2 | **Trunk** (built): rounded rump and tail root, humps growing out of the back, dewlap, udder and fleece blended in, tack still fitting; a triangle budget for every skin | 1 |
| 3 | **Legs and feet** (built): oval sections, real hocks and knees, cloven or single hooves by animal, paws with toes | 1 |
| 4 | **Collars, panniers and saddles** (built): laid on the skin itself; a collar square to the neck, baskets, saddlebags, a pack frame round a dromedary's hump | 2 |
| 5 | **Heads** (built): eyes, nostrils, mouth line, cheeks and brow, cupped ears; horns, antlers, tusks and hooves in their own colours; manes laid on the neck; markings with clean edges | 1 |
| 6 | **Livestock, animal by animal** (built): proportions tuned against references, young and sexes too | 2–5 |
| 7 | **Wild animals, animal by animal** (built): the same, against photos | 2–5 |

## How a skin is made (`item_art/body/skin/`)

1. `skin.rs` describes the body as **solids**: functions that say how far a point is outside them. The trunk and head go through the layout's own rings (`ringed.rs`), the neck, leg muscles, tail root, dewlap, udder and high shoulders are chains of oval tubes between sections (`solid.rs`, `muscles.rs`, `rump.rs`, `hanging.rs`, `hump.rs`): a chain's tubes meet without swelling where they join, where separate tubes would bulge. A camel's humps are oval balls sunk in the back. The rump rounds off from half way between the trunk's second and third rings, so it isn't flat behind. A fleece is not a shell on the trunk but the trunk itself grown by its thickness, with bent rows of locks (`Ringed::outside`). Everything is worked out from the `Layout`, so the young, sexes and bodies between two need no figures of their own.
2. `blend.rs` joins them, rounding each join over a given distance (its `soft`) rather than leaving a crease.
3. `grid.rs` takes a rough look at how much surface there is and picks the size of its cubes (smaller round the head: `FINE`, `Blend::add_fine`) so every animal's skin takes about the same triangles (`CROSSED`), within three times what its tubes took before PR 1. A part thinner than a cube is pinched through: draw it as a loft of its own that starts on the skin, as `shank.rs` does (`SHANK_FROM`). `grid.rs` and `surface.rs` then find where that shape's surface is and cover it in triangles ("surface nets"), with each corner's way out taken from the solids themselves. Only the left half is worked out; the right is its mirror, so solids are given for the **left side only**.
4. `animal.rs` adds what is too thin for the grid as lofts that start inside the skin: shanks and paws (`shank.rs`), the backs of the ears, a fringe, the tail from its root on, teats. The tail's root is high on the round of the rump (`tail_path`), which its bones and hair follow.

**Bending:** a point moves with the bone whose flesh it is in or nearest outside (`model/weights/flesh.rs`), not the nearest bone line as on other bodies: a barrel is so much thicker than a leg that its belly is nearer the thigh's bone than the spine, and a swinging leg would drag it along. Humps, wool and udder count as trunk (`Skin::of_trunk`).

**Time:** a release build made a model in about 7 ms (8 on average) in PR 3. PR 5 made marked animals about twice as quick, by cutting only along their edges and asking the neck's shape once: side by side on the same machine, development builds, a tiger went from 33 ms to 20, a wolf 22 to 12, a marked horse 22 to 12, a plain horse 10 to 8, with a face each. Most of it is asking how far points are outside the solids, so ask rarely: `grid.rs` only looks closely at blocks near the skin, and `Weigher` remembers each point, as a model's pieces, outline and skin share them.

**Legs** (`shank.rs`, `shank/`): the skin ends just above the hock and the knee (`muscles.rs`: `GASKIN`, `FOREARM`), tapering inside the shank, a loft of oval rings (`sections.rs`, from the measured horse and dog) from there to the foot. The shank's first rings are cast onto the skin and shaded with the skin's own ways out (`ring.rs`), so no ring shows where they meet; change a muscle there and the shank follows. A leg thinner than the skin's cubes (rabbits', hares', some young) gets a core up through the arm (`sections::core`). A ring's front and back are given apart, which is what makes a point of hock behind and a flat knee in front. Feet by `Feet` and `Toes`: `hoof.rs` (single, or cloven with dewclaws, hard-edged), `paw.rs` (four toes, a bear five, or a camel's and llama's two pads). `Parts::toes` in `shared::body` says which hoof an animal has; it is for models only.

**Heads.** `skin/face.rs` adds to the skin what a head's rings leave out: brows, cheeks or a jaw, and the end of the muzzle (a dog's or a cat's in two whisker pads), as oval balls by `Kind` of face (`details/face.rs`: horse, camel, cow, cloven, pig, rabbit, bear, hunter, told from feet, ears and rings: a cow, buffalo or bison is a cloven animal as broad across the brow as a third of its head). A head's back end is tucked into the neck (`skin/neck.rs`, `behind_neck`), or a horse's would stand out behind its ears.

What has colours of its own is one more piece, **details** (`details.rs`, `details/`), whose mesh has a colour for each triangle (`Shaped::paint`, `colours`) under a white material, so more on a face is no more to draw: eyes (`eyes.rs`), nose, nostrils and mouth (`nose.rs`), a pig's flat disc (`snout.rs`), the hollows of the ears and a tiger's and a leopard's false eyes behind them (`ears.rs`), horns, antlers and tusks (`horny.rs`, along `horns.rs`'s, `antlers.rs`'s and `mouth.rs`'s paths) and hooves. Hunters' eyes are turned to look ahead (`eyes.rs`, `ahead`), grazers' stay at the sides. Its places are shares of the head's length and turns round it, cast from inside onto the skin **as drawn** (`Face::on`), since triangles cut a little off a small muzzle. To tune a face, change its `Kind`'s row in `eyes.rs`, `nose.rs` or `skin/face.rs`, or add a `Kind`.

**Livestock's figures (PR 6).** The measured trunks (`COW`, `DOG`, `HORSE`) fit only a few animals, so each other kept kind has a trunk drawn by hand in `shared::body`'s `beasts/kept_trunks.rs`: a pig's arched back and round barrel, a goat's lean flank, a camel's tucked one, an alpaca's back rounded over the loin where a llama's is level. To tune an animal, start with its trunk, then the neck's pitch and radius, then the head; the skin, legs, tack and stages follow. `Sex::neck` thickens a male's neck. **Necks** follow `neck_curve.rs`'s `NeckCurve`: straight, or a camel's, leaving the breast level and turning up to the head; manes, collars and markings go by it too. A neck grown out of the whole depth of the breast (`head.rs`, `deep_rooted`: horses, llamas, a reindeer) runs smoothly from the withers and from the point of the chest, narrowing in a curve (`skin/neck.rs`, `eased`), and its crest runs on into the skull between the ears (`nape`); the trunk's last ring must be deep for it. A reindeer's ruff is hair hanging from its neck (`Coat::Ruff`, `ruff.rs`), drawn with the skin so that markings colour it. Llamas and alpacas have wool on the crown (`skin/face.rs`, `topknot`), a rabbit's hind feet are long and its forepaws small (`paw.rs`), and a pig's tail curls (`Tail::Curled`).

**Wild animals' figures (PR 7)** are tuned the same way, their trunks in `wild_trunks.rs` (hunters and the hare) and `game_trunks.rs` (deer, elk, antelope, bison, boar) and heads in `wild_heads.rs`, all drawn by hand. Hunters' necks are deep-rooted too (`head.rs`), so a wolf's or a lion's runs smoothly from its withers and breast. Keep a hunter's neck pitch at 45 or more: under that, `hit_location` takes its head for one carried upright. A cat's face is its own `Kind`.

**Manes** (`coat_hair/mane.rs`) are cast onto the neck from inside it, further round the longer they hang: a horse's crest, a stag's ruff, thicker and starting over the shoulders. A lion's (`lion_mane.rs`) is all round the neck, frames the face and hangs over the breast. A stag's antlers sweep back (`antlers.rs`, `SWEPT`), a reindeer's forwards. **Markings** (`marks/smooth.rs`) cut a triangle along the marking's edge, found on its sides, where they used to cut it in four; other bodies' faceted skins are still cut the old way (`marks/split.rs`). An animal's spots (`marks/dots.rs`) each stand round one corner of the skin, no two side by side, so they are small and even whatever the size of the triangles. Stripes are `marks/stripes.rs`: a tiger's narrower and closer than a brindle cow's, slanting over the shoulders and haunches. A bison's dark front leaves its hump paler, and a jackal's eel stripe is a saddle. A pale belly (`marks/belly.rs`) draws in between the legs and ends at the hips, so it has no straight edge there.

**Tack** (`tack.rs`, `tack/`) is laid on the body's own surface, found by rays from inside it (`fit.rs`), so it fits any beast that may wear it, birds and tortoises too. `strap.rs` is a band pulled tight all round (a collar, a girth), flat over hollows; `sheet.rs` something lying over the back (a pad, a blanket, a seat).

- **Collar** (`collar.rs`): square to the line from the neck's root to the chin, at the lowest of eight places from 0.12 to 0.68 of the way up it that is hardly longer round than the narrowest, so near the trunk on a long neck and in front of the shoulders on a bear or a bison. It lies over a mane (`Fit::over_mane`). It moves as the skin under it, its pouch with the neck. Changing a neck or a head moves it: keep some of the neck between those places narrower than the shoulders, and check the collar rows.
- **Panniers** (`panniers.rs`, `basket.rs`) and **saddlebags** (`saddle.rs`, `satchel.rs`) hang from just outside the widest of the body beside them, tops of the legs included, and move with the trunk.
- `place.rs` says where a load goes: between two humps, round one (a pad open over it, and for a saddle a wooden pack frame, `frame.rs`), or behind high shoulders.

A piece takes about 320 (collar), 1,140 (panniers) and 940 (saddle) triangles at most, counted apart from the beast's skin; a test holds them to it. Others check that a collar is square to its neck and in its place, and that no skin shows through. Check the sheets' tack rows after making a body fuller.

`Shaped` (`shaped.rs`) carries triangles with their normals through markings, pictures and models. A piece with no normals is faceted, as everything but animals and people's skins is. Add to it with `add_smooth` (shaded across edges, but for sharp ones) or `add_hard` (hooves, horns).

To add a muscle or any other lump: `blend.add(Solid::chain(&[...]), soft)` in `muscles.rs` or a file beside it. To check it, take sheets.

## Taking sheets

An ignored test draws every animal in scope: a picture an animal, a row for each sex and stage that looks different one with markings and each piece of tack it may wear, seen from the side, front, rear, three-quarters behind and in front, then at three moments of a walk. It draws the game's own meshes itself, so it needs no window:

`HOW_DEBUG_SHEETS=<folder> cargo test -p client --lib --features debug-api draw_animal_sheets -- --ignored`

`HOW_DEBUG_SHEETS_ONLY=Pig,Cattle` draws only those. `HOW_DEBUG_SHEETS_LEGS=true` draws the legs close up instead, `HOW_DEBUG_SHEETS_HEADS=true` the heads (from the side, front and three-quarters), and `HOW_DEBUG_SHEETS_TACK=true` only the tack, on every beast that may wear it. Beside the pictures, `numbers.txt` has each model's triangles and time to build, and `others.txt` a number for every other body's meshes: compare it with the last to see that nothing out of scope changed. Code: `item_art/tests/animal_sheets.rs`, drawing with `tests/sheets/`, which the people's sheets share (`people-models.md`).

## Left for later

- A marking has one colour, so a fox has no black legs beside its white chest, a tiger no white face beside its stripes, a wild dog no patches of three colours, and a tail's tip is always its coat's.
- A lynx has no ear tufts or black tail tip, and a white-tailed deer would need a marking of its own.
- A grown lion's mane is as full on a juvenile male, for its size.
- A dromedary's saddle sits on the front slope of its hump, a Bactrian camel's collar is tight against its front hump, and a pig's hams jut over the gaskin.
