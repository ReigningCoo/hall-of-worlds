# Changing creature models: how to

How a creature's model is put together, how to tune one, how to draw before and after sheets, and how to measure shapes again. For any chat changing how animals, peoples or what they wear look. The design and its rules are in [looks and sound](../design/looks-sound.md); the files are listed in [item_art](item_art.md); the bodies' figures in [shared: body](../shared/body.md). Birds, bats, reptiles, snakes, fish, oozes, floating eyes, insects, spiders and scorpions, and the void skin: [creature models](../creature-models.md), which builds on what is here. Paths are under `crates/client/src/item_art/` unless they say otherwise.

## Rules while working

- A change to looks is drawing only: `shared::body`'s figures also decide hit places, reach and collision, so change them only if there is no other way, and say so.
- Bodies outside the change keep exactly the triangles they had: compare `others.txt` (below).
- Skins stay under their triangle limits, which tests hold.
- Every vertex must keep its right body part and bones: the hit flash and the animation go by them.
- Take sheets before and after, then look in the game at the size creatures are seen at: outlines are not in the sheets.

## How an animal's skin is made (`body/skin/`)

1. `skin.rs` describes the body as **solids**: functions that say how far a point is outside them. The trunk and head go through the layout's own rings (`ringed.rs`), the neck, leg muscles, tail root, dewlap, udder and high shoulders are chains of oval tubes between sections (`solid.rs`, `muscles.rs`, `rump.rs`, `hanging.rs`, `hump.rs`): a chain's tubes meet without swelling where they join, where separate tubes would bulge. A camel's humps are oval balls sunk in the back. The rump rounds off from half way between the trunk's second and third rings, so it isn't flat behind. A fleece is not a shell on the trunk but the trunk itself grown by its thickness, with bent rows of locks (`Ringed::outside`). Everything is worked out from the `Layout`, so the young, sexes and bodies between two need no figures of their own.
2. `blend.rs` joins them, rounding each join over a given distance (its `soft`) rather than leaving a crease.
3. `grid.rs` takes a rough look at how much surface there is and picks the size of its cubes (smaller round the head: `FINE`, `Blend::add_fine`) so every animal's skin takes about the same triangles (`CROSSED`). A part thinner than a cube is pinched through: draw it as a loft of its own that starts on the skin, as `shank.rs` does (`SHANK_FROM`). `grid.rs` and `surface.rs` then find where that shape's surface is and cover it in triangles ("surface nets"), with each corner's way out taken from the solids themselves. Only the left half is worked out; the right is its mirror, so solids are given for the **left side only**.
4. `animal.rs` adds what is too thin for the grid as lofts that start inside the skin: shanks and paws (`shank.rs`), the backs of the ears, a fringe, the tail from its root on, teats. The tail's root is high on the round of the rump (`tail_path`), which its bones and hair follow.

**Bending:** a point moves with the bone whose flesh it is in or nearest outside (`model/weights/flesh.rs`), not the nearest bone line as on other bodies: a barrel is so much thicker than a leg that its belly is nearer the thigh's bone than the spine, and a swinging leg would drag it along. Humps, wool and udder count as trunk (`Skin::of_trunk`).

**Time:** a model takes roughly 8 to 20 ms to build in a development build. Most of it is asking how far points are outside the solids, so ask rarely: `grid.rs` only looks closely at blocks near the skin, and `Weigher` remembers each point, as a model's pieces, outline and skin share them.

**Legs** (`shank.rs`, `shank/`): the skin ends just above the hock and the knee (`muscles.rs`: `GASKIN`, `FOREARM`), tapering inside the shank, a loft of oval rings (`sections.rs`, from the measured horse and dog) from there to the foot. The shank's first rings are cast onto the skin and shaded with the skin's own ways out (`ring.rs`), so no ring shows where they meet; change a muscle there and the shank follows. A leg thinner than the skin's cubes (rabbits', hares', some young) gets a core up through the arm (`sections::core`). A ring's front and back are given apart, which is what makes a point of hock behind and a flat knee in front. Feet by `Feet` and `Toes`: `hoof.rs` (single, or cloven with dewclaws, hard-edged), `paw.rs` (four toes, a bear five, or a camel's and llama's two pads). `Parts::toes` in `shared::body` says which hoof an animal has; it is for models only.

**Heads.** `skin/face.rs` adds to the skin what a head's rings leave out: brows, cheeks or a jaw, and the end of the muzzle (a dog's or a cat's in two whisker pads), as oval balls by `Kind` of face (`details/face.rs`: horse, camel, cow, cloven, pig, rabbit, bear, hunter, told from feet, ears and rings: a cow, buffalo or bison is a cloven animal as broad across the brow as a third of its head). A head's back end is tucked into the neck (`skin/neck.rs`, `behind_neck`), or a horse's would stand out behind its ears.

What has colours of its own is one more piece, **details** (`details.rs`, `details/`), whose mesh has a colour for each triangle (`Shaped::paint`, `colours`) under a white material, so more on a face is no more to draw: eyes (`eyes.rs`), nose, nostrils and mouth (`nose.rs`), a pig's flat disc (`snout.rs`), the hollows of the ears and a tiger's and a leopard's false eyes behind them (`ears.rs`), horns, antlers and tusks (`horny.rs`, along `horns.rs`'s, `antlers.rs`'s and `mouth.rs`'s paths) and hooves. Hunters' eyes are turned to look ahead (`eyes.rs`, `ahead`), grazers' stay at the sides. Its places are shares of the head's length and turns round it, cast from inside onto the skin **as drawn** (`Face::on`), since triangles cut a little off a small muzzle. To tune a face, change its `Kind`'s row in `eyes.rs`, `nose.rs` or `skin/face.rs`, or add a `Kind`.

**Livestock's figures.** The measured trunks (`COW`, `DOG`, `HORSE`) fit only a few animals, so each other kept kind has a trunk drawn by hand in `shared::body`'s `beasts/kept_trunks.rs`: a pig's arched back and round barrel, a goat's lean flank, a camel's tucked one, an alpaca's back rounded over the loin where a llama's is level. To tune an animal, start with its trunk, then the neck's pitch and radius, then the head; the skin, legs, tack and stages follow. `Sex::neck` thickens a male's neck. **Necks** follow `neck_curve.rs`'s `NeckCurve`: straight, or a camel's, leaving the breast level and turning up to the head; manes, collars and markings go by it too. A neck grown out of the whole depth of the breast (`head.rs`, `deep_rooted`: horses, llamas, a reindeer) runs smoothly from the withers and from the point of the chest, narrowing in a curve (`skin/neck.rs`, `eased`), and its crest runs on into the skull between the ears (`nape`); the trunk's last ring must be deep for it. A reindeer's ruff is hair hanging from its neck (`Coat::Ruff`, `ruff.rs`), drawn with the skin so that markings colour it. Llamas and alpacas have wool on the crown (`skin/face.rs`, `topknot`), a rabbit's hind feet are long and its forepaws small (`paw.rs`), and a pig's tail curls (`Tail::Curled`).

**Wild animals' figures** are tuned the same way, their trunks in `wild_trunks.rs` (hunters and the hare) and `game_trunks.rs` (deer, elk, antelope, bison, boar) and heads in `wild_heads.rs`, all drawn by hand. Hunters' necks are deep-rooted too (`head.rs`), so a wolf's or a lion's runs smoothly from its withers and breast. Keep a hunter's neck pitch at 45 or more: under that, `hit_location` takes its head for one carried upright. A cat's face is its own `Kind`.

**Manes** (`coat_hair/mane.rs`) are cast onto the neck from inside it, further round the longer they hang: a horse's crest, a stag's ruff, thicker and starting over the shoulders. A lion's (`lion_mane.rs`) is all round the neck, frames the face and hangs over the breast. A stag's antlers sweep back (`antlers.rs`, `SWEPT`), a reindeer's forwards. **Markings** (`marks/smooth.rs`) cut a triangle along the marking's edge, found on its sides; a faceted skin's are cut in four instead (`marks/split.rs`). An animal's spots (`marks/dots.rs`) each stand round one corner of the skin, no two side by side, so they are small and even whatever the size of the triangles. Stripes are `marks/stripes.rs`: a tiger's narrower and closer than a brindle cow's, slanting over the shoulders and haunches. A bison's dark front leaves its hump paler, and a jackal's eel stripe is a saddle. A pale belly (`marks/belly.rs`) draws in between the legs and ends at the hips, so it has no straight edge there.

**Tack** (`tack.rs`, `tack/`) is laid on the body's own surface, found by rays from inside it (`fit.rs`), so it fits any beast that may wear it, birds and tortoises too. `strap.rs` is a band pulled tight all round (a collar, a girth), flat over hollows; `sheet.rs` something lying over the back (a pad, a blanket, a seat).

- **Collar** (`collar.rs`): square to the line from the neck's root to the chin, at the lowest of eight places from 0.12 to 0.68 of the way up it that is hardly longer round than the narrowest, so near the trunk on a long neck and in front of the shoulders on a bear or a bison. It lies over a mane (`Fit::over_mane`). It moves as the skin under it, its pouch with the neck. Changing a neck or a head moves it: keep some of the neck between those places narrower than the shoulders, and check the collar rows.
- **Panniers** (`panniers.rs`, `basket.rs`) and **saddlebags** (`saddle.rs`, `satchel.rs`) hang from just outside the widest of the body beside them, tops of the legs included, and move with the trunk.
- `place.rs` says where a load goes: between two humps, round one (a pad open over it, and for a saddle a wooden pack frame, `frame.rs`), or behind high shoulders.

A piece takes about 320 (collar), 1,140 (panniers) and 940 (saddle) triangles at most, counted apart from the beast's skin; a test holds them to it. Others check that a collar is square to its neck and in its place, and that no skin shows through. Check the sheets' tack rows after making a body fuller.

`Shaped` (`shaped.rs`) carries triangles with their normals through markings, pictures and models. A piece with no normals is faceted. Add to it with `add_smooth` (shaded across edges, but for sharp ones) or `add_hard` (hooves, horns).

To add a muscle or any other lump: `blend.add(Solid::chain(&[...]), soft)` in `muscles.rs` or a file beside it. To check it, take sheets.

## Animals' known gaps

- A marking has one colour, so a fox has no black legs beside its white chest, a tiger no white face beside its stripes, a wild dog no patches of three colours, and a tail's tip is always its coat's.
- A lynx has no ear tufts or black tail tip, and a white-tailed deer would need a marking of its own.
- A grown lion's mane is as full on a juvenile male, for its size.
- A dromedary's saddle sits on the front slope of its hump, a Bactrian camel's collar is tight against its front hump, and a pig's hams jut over the gaskin.

## How a people's body is made (`body/person.rs`)

Everyone who wears things: every people, the beast peoples, and the upper halves of the centaur, drider and scorpion man (`skin::is_person`, the same kinds as `Layout::worn_frame`).

It uses the animals' way of blending solids into a skin (above).

1. **The outline** (`skin/outline.rs`) is what worn things are fitted to: the trunk's ovals, straight from ring to ring, the round neck, shoulders, upper arms and thighs. Underclothes lie only 1.5 mm outside it.
2. **The solids** (`skin/person.rs`, `skin/torso.rs`) are the same shapes a little smaller, blended: the trunk smooth from ring to ring and rounded off between the legs, the round of the shoulder with the upper arm, the thighs, the seat, the neck. `Torso::hollows` carves the spine, breastbone, the line under the chest and the cleft of the seat *into* it. **Shape is made by taking away, never by adding outside the outline**: `Blend::outline` holds the whole skin inside it, eased over 10 mm so no crease shows.
3. **The arms and legs** below are too thin for the skin's cubes. `person/cut.rs` cuts the skin straight across the upper arm (0.6 of the way down) and the thigh (0.45), and `person/oval.rs` goes on from the very points of the cut through ovals (`arm.rs`, `leg.rs`: outer and inner side, front and back as shares, never over 1, of how thick sleeves and hose take the limb to be). So it is one closed surface, open only inside the hands and feet; a test checks every edge.
4. **Underwear** (`person/underwear.rs`) splits the skin along its hems, a piece of its own in white. `Colours::sex` says whether there is a top: a woman's (`Colours::top()`), set by `character_look_at`.
5. **The head** (`person/head.rs`) goes on from a cut across the neck (0.42 of the way up), so neck, jaw and skull are one surface. Beast peoples' heads are blended into the skin itself ("How beast peoples are made").
6. **The build** (`person/build.rs`) says how much of the outline each people and each sex fills, never over all of it: see "How peoples differ".

**Sitting:** `model/weights/hips.rs` keeps flesh and clothes above a hip joint with the trunk and hands them over to the thigh smoothly below it, by height alone, so skin and what lies over it bend alike. A garment needs rows of points about every 40 mm there to fold with the hips (`armour/waist/cover.rs`, `sheet`; the mail skirt had two in all, and the seat came through). Going by the nearest bone alone, the sides of the hips swung back as someone sat down, out through their clothes.

**Raising an arm:** `model/weights/shoulders.rs` lets the body, and what is worn on it, go only with the shoulder end of the upper arm (its first 0.3), and hands even that over to the trunk between 0.65 and 0.75 of the way down: below the seam where the arm's skin and sleeves go on (0.64 at most) and above every waist (a kobold's, at 0.85, is the nearest). The elbow hangs beside the waist, so by the nearest bone alone a punch dragged the belt and waistband up with it. Taurs' upper bodies don't have this yet.

A skin is remembered by its `Layout` (`remembered`, 64 of them), since a crowd shares a few bodies: the trunk and the edges it is cut at. Arms and legs go on from those each time, as hands and feet differ with what is held and worn.

## How hands and feet are made

**Hands.** `hand/` is where a hand's fingers and thumb are, as lines through their joints (`Digit`), for this many digits (`Parts::digits`: 5; 4 for kobolds and lizardfolk, 3 for birdfolk; half the kind's fingers, tested). Bare hands (`body/person/hand.rs`), gloves and gauntlets (`armour/hands`, `clothing/gloves.rs`) are all built along the same lines, so they agree in every grip:

- `Grip::Flat` in gloves' own pictures, `Relaxed` when empty, `Closed` round something lying across the palm, `Upright` the same turned forwards at the wrist (bows, spears, shields). `Grips::of(worn)` says which hand does which, by `held.rs`' `Hold`.
- What is held goes where the closed fingers go round (`Shape::held_at`), not through the middle of the hand.
- The hand is still one bone. Each finger is a tube with a ring of points at each joint, so finger bones can come later.
- The arms' skin bends apart from the rest (`Bends::Arms`): the wrist shares its points between forearm and hand by a plane across it (`model/weights/hands.rs`), and gloves go with it (`Cover::Arm`).

**Feet.** `foot_shape.rs` is the room a person's foot takes up, heel, arch, ball and toes; the bare foot (`body/person/foot.rs`) is inside it and shoes and foot armour are made round it (`armour/feet/last.rs`), tested. Kobolds and lizardfolk stand on a pad with four clawed toes, birdfolk on a bird's toes (`foot/clawed.rs`), a minotaur on cloven hooves below a pastern; hooves and claws are in their own colour (`foot/horny.rs`).

**Covered.** `Ends::of(worn)`: fingers inside gloves, and toes, claws and hooves inside shoes, hose or socks, are not drawn, so none can poke out. Fingerless gloves, sandals and classical foot guards show them, and backless shoes a hoof or a bird's foot.

**Tails** of upright peoples are held out behind, nearly level (`tail_path`), so none hangs into sight between the legs from in front (owner).

## How a head and face are made

**The shape** is `face_shape.rs`' `FaceShape`: how far the skin is from the middle of the head in 19 rows by 12 columns a side, in shares of the head's half width, height and depth, so every people's head has it at its own size. It is measured from MakeHuman's base person by `cargo xtask shapes` (`shared::body::PERSON_FACE`; `cargo xtask test` checks it), then settled to fit what is worn on heads: the skull kept inside the rounded head (`Frame::head`) everything is built round, the lower face 0.12 further back, and only 0.6 of the nose's reach past the skull.

- `FaceShape::on(turn, rise, off)` is a point laid on the skin as drawn: degrees round from the front, degrees up. Everything on a face goes through it, so it follows any shape or size of head.
- `head::shape(layout)` is `None` for beasts' heads and between two bodies while shapeshifting, which keep the old head and no face.
- **To change a people's face**, change its `Features` (below); eyes, lips, beards and hairlines follow the skin. What stands further out than `front` (the profile neck pieces and cloth go round) will poke through: a test tells.

**On it** (`body/details/person.rs`): eyes (white, iris, pupil, glint, lash line), brows in the hair's colour, lips tinted from the skin, nostrils, the hollows of the ears, tusks. Eyes are a people's colour: there is no look for their colour yet.

**Ears** (`body/person/ear.rs`): a rim round a hollow, drawn out to a point by `Parts::ears`. `Ends::ears_hidden` leaves them out under helmets, hoods and linen coifs reaching below their middle, and under long hair unless they are long (40 mm), which stand out of it.

**Hair** is smooth, from a hairline by degrees round (`hair/scalp.rs`, `HAIRLINE`) and thinning into the skin; beards lie on the jaw (`beard.rs`), and what hangs is tapering ovals (`lock.rs`). Under linen caps long hair is pressed flat (`Cover::pressed`).

**Known:** the face disappears at the first step of a shapeshift to a beast. Under some hats a corner of the hair shows in front of the ear.

## How peoples differ

No figure in `Layout` or `Frame` was changed for looks: reach, hit places and how clothes are cut are what they were. `Parts::people` (`shared::body::People`) and `Parts::sex` (set by `Layout::of_gender`) only say which to draw. Neutral is halfway between man and woman throughout; shapeshifting draws neutral bodies.

- **Build** (`body/person/build.rs`): shares of the outline by people, times those by sex: breadth, front and back at hips, waist, chest and shoulders, the slope of the neck, arms, legs, and how deep the lines of the chest and spine are. A dwarf and a giant fill theirs, a goblin's and an elf's are carved well in. `skin/person.rs` adds a yoke from neck to shoulder, so the arms of slight ones join on. As the outline can't be left, shoulders stay a little square on everyone.
- **Face** (`face_shape/features.rs`, `features/`): `Features` has a jaw, `Bump`s pushing the measured face out or in round a direction (`bumps.rs`, with a man's and a woman's own), eyes (size, tilt, colours), brows, lips, ears (size, reach, out, up), tusks, hairline and beard. Each people's are in `peoples.rs`.
- **Stance** (`common::rig::Posture` on the `Rig`; each people's in `model/posture.rs`; laid over every pose by `animation/posture.rs`, `carry`): lean, knees, arms and elbows. An orc slouches, a goblin crouches, a dwarf's and a giant's arms are held off the body. Limbs busy with anything (`free`) go where they would, and the lean halves, or sitting would fold the hips more than clothes can. Only looks: nothing moves on the ground.
- **Halfling feet** (`foot/hairy.rs`): long, broad and hairy, only while nothing is on them.
- **To tune one**, change its row in those three places, draw sheets, and run `body/person/tests.rs` and `people_dressed_tests.rs`. Too much out shows as skin through a hood, collar or underclothes. Behind a closed helmet, and below the eyes behind cloth over the mouth (`Ends::face`, `FaceCover`), the face is pressed flat, or a goblin's nose came out through it; an orc's tusks are left out there.
- A woman never has a beard drawn, also when a kind's usual looks have one.

**Known:** dressed, the sexes look alike but for face and hair, since clothes keep one cut (owner's decision). A stooping people's feet tilt very slightly, as the skin shares points between shin and foot.

## How beast peoples are made

The kobold, lizardfolk, minotaur and birdfolk have rows of their own in `People` (build, stance; their faces are the parts below, not `Features`). No figure of the frame changed.

- **Heads** (`body/skin/beast_head.rs`): `beast_shape` is the head's rings as drawn (the layout's measured ones, a lizard's skull flattened and a bull's brow in one slope, a bird's its own), blended with the neck as one solid, on finer cubes (`Blend::more`). `Outline`'s `HeadRoom` lets it out of the round head only in front, below the brow, where open helmets leave it bare.
- **On them:** eyes, nostrils and mouths by the animals' `body/details/` (`Kind::Reptile`, `Kind::Bird`; a bull has what cattle have), a birdfolk's beak of two halves (`beak.rs`), the bull's ears, horns and tail tuft (`beast_people.rs`).
- **Tails** (`body/person/tail.rs`) go on from a cut across the skin behind, as limbs do; underwear leaves a ring of skin round the root.
- **Feathers** (`body/plumage.rs`): three rows of overlapping feathers along a birdfolk's arms, and a fan for a tail. They hang from the arm bones.
- **Scales, feathers and hide** (`body/hide.rs`) are only shades of the one colour: darker along the back, each triangle a little lighter or darker by where it is.
- **Legs bent on their toes** (kobold, lizardfolk) are drawn standing straight in hose, trousers, skirts and boots (`Ends::standing`), as garments are cut for straight legs, so nothing comes through and both are in the dressed tests. Bare, or in armour of the upper body alone, they are bent.
- **Taurs' joins** (`body/skin/join.rs`): a sweep of coat, found by rays from the waist onto the blend of the beast and the person, ending in an even edge 3 mm off the person's skin and inside clothes.
- **Underwear** is blue-grey on skins too pale to show white on (`underwear::colour_on`: a birdfolk's).

**Known:** hose, trousers and boots a taur can never wear are still drawn hanging under it if put on by force, as the sheets do. A closed helmet does not go over a snout (`shared::wear`). Feathers on a birdfolk's arms come out through sleeves on purpose.

## How what is worn is made to fit

Both sexes wear the same garments, in one cut (owner), built on `Frame`'s figures.

- **Soft or hard** (`armour/made.rs`, `Made::soft`): cloth, leather, padding, mail and soft shoes are shaded smooth, as one surface where their parts meet (`Model::shaded`, `body/smooth.rs`); plate, scales, splints and fittings keep every edge. Shading adds no triangles. A new form implements `Made`, and `picture_parts` and `dressed` do the rest, for pictures and models alike.
- **Shoulders:** a whole sleeve is closed over the round of the shoulder and slopes up towards the neck (`capped_sleeve`, `armour/arms/path.rs`), to meet the yoke (`over_shoulders`) a coat, shirt or soft armour has round the neck.
- **Mail** is rows of rings every 15 mm, laid on its outer face (`armour/marks.rs`, `rings`), which nothing sinks into. Legwear made only for the front is tied across the open back with straps.
- **Two layers at one place** flicker. Soft armour's hem is tucked in under waist pieces, and belts, sashes and waistbands lie 6 mm clear of the cloth where no armour is over them, with a row every 15 mm so they fold with it. Underclothes with nothing over them stand up to 9 mm off the skin, not 2.5 (`Fit::Shown`), or a bent back came through.
- **Heads:** an opening in a hood or veil is round at its ends (`rows_down` in `clothing/skull.rs` puts rows close to them), linen caps rise above the brow in front (`under/crown.rs`), and a nasal bar stands out as it goes down.
- **To check a new one:** draw sheets standing, walking and sitting, men and women, and run `people_dressed_tests.rs`, `armour/worn/tests.rs` and its place's own tests.

**Known:** plate leaves white underwear in sight under a fauld's front, and a dwarf's skin a line above short hose. A goblin's thin neck leaves collars and coif skirts standing off. A corner of hair in front of the ear shows under some caps, like a sideburn. Sitting, a speck of an orc's back can show through a bodice.

## Taking sheets

Sheets draw the game's own meshes in a test, so they need no window or graphics card.

### Animals

An ignored test draws every animal in scope: a picture an animal, a row for each sex and stage that looks different one with markings and each piece of tack it may wear, seen from the side, front, rear, three-quarters behind and in front, then at three moments of a walk. It draws the game's own meshes itself, so it needs no window:

`HOW_DEBUG_SHEETS=<folder> cargo test -p client --lib --features debug-api draw_animal_sheets -- --ignored`

`HOW_DEBUG_SHEETS_ONLY=Pig,Cattle` draws only those. `HOW_DEBUG_SHEETS_LEGS=true` draws the legs close up instead, `HOW_DEBUG_SHEETS_HEADS=true` the heads (from the side, front and three-quarters), and `HOW_DEBUG_SHEETS_TACK=true` only the tack, on every beast that may wear it. Beside the pictures, `numbers.txt` has each model's triangles and time to build, and `others.txt` a number for every other body's meshes: compare it with the last to see that nothing out of scope changed. Code: `tests/animal_sheets.rs`, drawing with `tests/sheets/`, which the people's sheets share (below).

### Peoples

An ignored test draws every people: a picture each, a bare man and woman and then seven sets of clothes and armour (`tests/people_sheets/sets.rs`), a row each, from the side, front, rear, three-quarters behind and in front, then at three moments of a walk. It needs no window:

`HOW_DEBUG_SHEETS=<folder> cargo test -p client --lib --features debug-api draw_people_sheets -- --ignored`

`HOW_DEBUG_SHEETS_ONLY=Human,Dwarf` draws only those, `HOW_DEBUG_SHEETS_BARE=true` only the bare rows, `HOW_DEBUG_SHEETS_WOMEN=true` the clothes on women, `HOW_DEBUG_SHEETS_TRUNK=true` knees to chin close up, `_LEGS` and `_HEADS` those, `_HANDS` and `_FEET` those with sets of their own (`people_sheets/ends.rs`: things held, gloves, footwear), `_HEADS` shows every way of wearing hair and a beard and one of each thing worn on a head or neck (`people_sheets/heads.rs`; `HOW_DEBUG_SHEETS_WORN=true` only the worn), `HOW_DEBUG_SHEETS_SITTING=true` sits them down where they would stand, `HOW_DEBUG_SHEETS_REACHING=1.55` raises their arms that many radians there (as in a punch; 2.6 as in a spell; not birdfolk's wings), and `HOW_DEBUG_SHEETS_SIDE=480` makes each drawing that many pixels across (300 otherwise). `numbers.txt` and `others.txt` are as for the animals: compare `others.txt` with the last to see nothing out of scope changed. The drawing itself is shared with the animals' (`tests/sheets/`).

`tests/people_dressed_tests.rs` tries every people in every set, standing, walking, sitting and with their arms held out (and women standing and with arms out), and fails if more than 4% of the skin (underwear counted) is out through what is worn (what there is shows mostly at necklines). It does the same for a human's, a goblin's, a dwarf's, an orc's and a giant's face in every hair, beard and head or neck piece (3%, over a bald head's own).

### Other creatures

`draw_creature_sheets`, in the same way: see [creature models](../creature-models.md). `HOW_DEBUG_SHEETS_HEADS=true` draws their heads and `HOW_DEBUG_SHEETS_COLOURS=true` the colours they come in.

## Measuring shapes again (`cargo xtask shapes [rings=10]`)

The proportions of the cow's, dog's and horse's trunks and legs, of the wolf's, cow's, dog's, horse's and reptile's heads, and of a person's trunk, head and face are measured from MakeHuman meshes by a tool, and copied by hand into `crates/shared/src/body/` (`measured.rs`, `measured_heads.rs`, `measured_person.rs`, `measured_face.rs`). `cargo xtask test` fails if the copied figures stop matching what the tool measures. The tool is `xtask/src/shapes.rs` and `xtask/src/shapes/`. The game never loads a mesh.

1. The sources are in `spare_assets/makehuman/`: the base person (`base.obj`, 19,158 vertices, of which the first 13,380 are the skin and the rest helpers and joints; decimetres, y up, z forwards, x across) and targets that reshape it. A target is text, one `<vertex index> <dx> <dy> <dz>` a line with `#` comments; applying it adds the offsets to the base's vertices. That folder's `README.md` has each file's link, author, licence and date.
2. To measure another animal, take its target from JALdMIC's packs (CC BY), add it to that folder with a line in the `README.md`, and keep the credits in `docs/credits.md` and `ATTRIBUTION.md` right. Pack `animal04` has whole bodies on four legs (cow, dog, horse, donkey), `animal03` heads on a person's shoulders (wolf, cow, dog, bear, cat, lion, tiger, rabbit, squirrel), `animal02` ears and muzzles, `animal01` (CC0) a pig's nose and donkey and horse heads. They are at `https://files2.makehumancommunity.org/asset_packs/<pack>/<pack>_ccby.zip` for `animal03` and `animal04` (`files.` is the mirror of `files2.`), and listed at `https://static.makehumancommunity.org/assets/index.html`. Some are cartoons: skip those.
3. Never copy MakeHuman's code (AGPL) or its Blender tool's (GPL). Our own readers of the two text formats are fine.
4. Run `cargo xtask shapes` and copy its tables unchanged.

What the figures mean:

- **Beasts** are in thousandths of the height at the withers (the top of the back over the forefeet), so a figure × our animal's withers ÷ 1000 is millimetres. Only proportions come from the meshes: each animal keeps our own size, head length and carriage. The meshes stand with their forefeet about a twentieth of their height above the hind ones, so the tool levels them first.
- **A trunk is 10 rings** (`RINGS`) from the rump's tip to the neck's base, the same count on every body so that shapeshifting blends ring by ring. Belly and back are read on the body's middle line and the half width only between them, so a leg below the belly is left out but the shoulder's and thigh's muscle beside the trunk counts. The first ring has next to no width, and the last is already climbing into the neck.
- **Legs** are cut every 50 thousandths while they stand clear of the trunk. A leg's top row or two can take in part of the trunk and read large.
- **A head is 8 rings** (`HEAD_RINGS`) from the `head` joint to the nose's tip, in thousandths of the head's length, cut off at the jaw's underside, its half width taken below the top quarter to leave out the ears.
- **A person** is measured standing, in thousandths of the height, front and back from a line straight up through the hip joints. Widths on our bodies stay the frame's and only depths follow the mesh, fading in from the hip joints to the waist: shaping the hips as well sinks tassets and chausses' seats into the belly.
- **A beast people's head** is placed by fitting the measured person's head to the frame's oval and putting the other head where it sits on the same body. The skull stays inside the oval helmets are built round and the muzzle under the brow.
- The meshes have no tails, horns or birds. Trunks and heads the meshes don't fit are drawn by hand in the same terms (`body/beasts/kept_trunks.rs`, `wild_trunks.rs`, `game_trunks.rs`, `drawn_heads.rs`, `wild_heads.rs`).

## Bending and posing one to check it

A development copy with the debug API: `client.stride {phase, pace}` holds every walk at a point of its stride, and `client.stride {off: true}` stops animation so `client.pose` can bend a joint by name on every model in sight (`rest` puts them back). Joints are named by `common::RigJoint::name`: `arm.left.1` the elbow, `leg.right.1` the knee, `neck`, `upper.` before a taur's upper body, `jointedleg.left.2.1` a spider's third leg's knee. `client.act` holds an action, `client.gesture` casts. The debug menu's Item Pictures show bodies large. See [animation](animation.md).

## Measuring what a change costs

Compare graphics-card cycles rather than milliseconds, two runs each in turn, in the inn's main room: a sleeping screen holds the game to a few frames a second and the card's clock down. `client.radiance` gives the passes' times and `nvidia-smi` the clock. `numbers.txt` beside the sheets has triangles and time to build.
