# Plan: realistic peoples

Every people's model as a believable body: one continuous skin, hands, feet and faces, each people told apart, and clothes to match, in 6 PRs. Approved by the owner on 2026-12-22, after the animals (`animal-models.md`).

## Scope

- **In:** everyone who wears things: every people, the beast peoples, and the upper halves of the centaur, drider and scorpion man (`skin::is_person`, the same kinds as `Layout::worn_frame`; a test checks).
- **Out:** every other body, which keeps exactly the triangles it had.

## Owner's decisions

- Bare bodies stay as plain as a shop dummy, on every people, sex and age: no nipples, genitals or other sexual detail.
- **Everyone has plain white underwear** (2026-12-22): tight shorts, and a short top on women. Colour only, painted on the skin, so nothing fits differently.
- Male and female differ modestly (shoulders, waist, hips, jaw), so the same clothes and armour fit both (PR 4).
- What is worn must still fit: the skin keeps inside the outline clothes are built on, and `Frame`'s figures don't change unless there is no other way.
- At most 3 times the triangles a bare body took before PR 1 (6,600 for the smallest).

## PRs

| PR | What | Needs |
| --- | --- | --- |
| 1 | **Body** (built): one smooth skin from neck to ankles, underwear, sheets for people, a test that no skin shows through clothes | |
| 2 | **Hands and feet** (built): palm, thumb and fingers, open or closed round what is held; feet with heel and toes. No finger bones yet | 1 |
| 3 | **Faces** (built): eyes, brows, nose, mouth, jaw, ears, a neck flowing into the head; hair, beards and helmets still fitting | 1 |
| 4 | **Peoples** (built): human, halfling, dwarf, elf, orc, goblin, giant, each with its own face, build and stance; male and female told apart | 2, 3 |
| 5 | **Beast peoples** (built): kobold, lizardfolk, minotaur, birdfolk; the joins of centaur, drider and scorpion man | 4 |
| 6 | **Clothes and armour:** soft things smooth-shaded, plate keeping hard edges; every kind of garment checked on every people | 5 |

## How a body is made (`item_art/body/person.rs`)

It uses the animals' way of blending solids into a skin (`animal-models.md`, "How a skin is made").

1. **The outline** (`skin/outline.rs`) is what worn things are fitted to: the trunk's ovals, straight from ring to ring, the round neck, shoulders, upper arms and thighs. Underclothes lie only 1.5 mm outside it.
2. **The solids** (`skin/person.rs`, `skin/torso.rs`) are the same shapes a little smaller, blended: the trunk smooth from ring to ring and rounded off between the legs, the round of the shoulder with the upper arm, the thighs, the seat, the neck. `Torso::hollows` carves the spine, breastbone, the line under the chest and the cleft of the seat *into* it. **Shape is made by taking away, never by adding outside the outline**: `Blend::outline` holds the whole skin inside it, eased over 10 mm so no crease shows.
3. **The arms and legs** below are too thin for the skin's cubes. `person/cut.rs` cuts the skin straight across the upper arm (0.6 of the way down) and the thigh (0.45), and `person/oval.rs` goes on from the very points of the cut through ovals (`arm.rs`, `leg.rs`: outer and inner side, front and back as shares, never over 1, of how thick sleeves and hose take the limb to be). So it is one closed surface, open only inside the hands and feet; a test checks every edge.
4. **Underwear** (`person/underwear.rs`) splits the skin along its hems, a piece of its own in white. `Colours::sex` says whether there is a top: a woman's (`Colours::top()`), set by `character_look_at`.
5. **The head** (`person/head.rs`) goes on from a cut across the neck (0.42 of the way up), so neck, jaw and skull are one surface. Beast peoples' heads are blended into the skin itself ("How beast peoples are made").
6. **The build** (`person/build.rs`) says how much of the outline each people and each sex fills, never over all of it: see "How peoples differ".

**Sitting:** `model/weights/hips.rs` keeps flesh and clothes above a hip joint with the trunk and hands them over to the thigh smoothly below it, by height alone, so skin and what lies over it bend alike. A garment needs rows of points about every 40 mm there to fold with the hips (`armour/waist/cover.rs`, `sheet`; the mail skirt had two in all, and the seat came through). Going by the nearest bone alone, the sides of the hips swung back as someone sat down, out through their clothes.

A skin is remembered by its `Layout` (`remembered`, 64 of them), since a crowd shares a few bodies: the trunk and the edges it is cut at. Arms and legs go on from those each time, as hands and feet differ with what is held and worn.

## How hands and feet are made

**Hands.** `item_art/hand/` is where a hand's fingers and thumb are, as lines through their joints (`Digit`), for this many digits (`Parts::digits`: 5; 4 for kobolds and lizardfolk, 3 for birdfolk; half the kind's fingers, tested). Bare hands (`body/person/hand.rs`), gloves and gauntlets (`armour/hands`, `clothing/gloves.rs`) are all built along the same lines, so they agree in every grip:

- `Grip::Flat` in gloves' own pictures, `Relaxed` when empty, `Closed` round something lying across the palm, `Upright` the same turned forwards at the wrist (bows, spears, shields). `Grips::of(worn)` says which hand does which, by `held.rs`' `Hold`.
- What is held goes where the closed fingers go round (`Shape::held_at`), not through the middle of the hand.
- The hand is still one bone. Each finger is a tube with a ring of points at each joint, so finger bones can come later.
- The arms' skin bends apart from the rest (`Bends::Arms`): the wrist shares its points between forearm and hand by a plane across it (`model/weights/hands.rs`), and gloves go with it (`Cover::Arm`).

**Feet.** `foot_shape.rs` is the room a person's foot takes up, heel, arch, ball and toes; the bare foot (`body/person/foot.rs`) is inside it and shoes and foot armour are made round it (`armour/feet/last.rs`), tested. Kobolds and lizardfolk stand on a pad with four clawed toes, birdfolk on a bird's toes (`foot/clawed.rs`), a minotaur on cloven hooves below a pastern; hooves and claws are in their own colour (`foot/horny.rs`).

**Covered.** `Ends::of(worn)`: fingers inside gloves, and toes, claws and hooves inside shoes, hose or socks, are not drawn, so none can poke out. Fingerless gloves, sandals and classical foot guards show them, and backless shoes a hoof or a bird's foot.

**Tails** of upright peoples are held out behind, nearly level (`tail_path`), so none hangs into sight between the legs from in front (owner, 2026-12-22).

**Known, for later PRs:** sleeves and torsos leave gaps at the shoulders where skin or lining shows (PR 6).

## How a head and face are made

**The shape** is `item_art/face_shape.rs`' `FaceShape`: how far the skin is from the middle of the head in 19 rows by 12 columns a side, in shares of the head's half width, height and depth, so every people's head has it at its own size. It is measured from MakeHuman's base person by `cargo xtask shapes` (`shared::body::PERSON_FACE`; `cargo xtask test` checks it), then settled to fit what is worn on heads: the skull kept inside the rounded head (`Frame::head`) everything is built round, the lower face 0.12 further back, and only 0.6 of the nose's reach past the skull.

- `FaceShape::on(turn, rise, off)` is a point laid on the skin as drawn: degrees round from the front, degrees up. Everything on a face goes through it, so it follows any shape or size of head.
- `head::shape(layout)` is `None` for beasts' heads and between two bodies while shapeshifting, which keep the old head and no face.
- **To change a people's face**, change its `Features` (below); eyes, lips, beards and hairlines follow the skin. What stands further out than `front` (the profile neck pieces and cloth go round) will poke through: a test tells.

**On it** (`body/details/person.rs`): eyes (white, iris, pupil, glint, lash line), brows in the hair's colour, lips tinted from the skin, nostrils, the hollows of the ears, tusks. Eyes are a people's colour: there is no look for their colour yet.

**Ears** (`body/person/ear.rs`): a rim round a hollow, drawn out to a point by `Parts::ears`. `Ends::ears_hidden` leaves them out under helmets, hoods and linen coifs reaching below their middle, and under long hair unless they are long (40 mm), which stand out of it.

**Hair** is smooth, from a hairline by degrees round (`hair/scalp.rs`, `HAIRLINE`) and thinning into the skin; beards lie on the jaw (`beard.rs`), and what hangs is tapering ovals (`lock.rs`). Under linen caps long hair is pressed flat (`Cover::pressed`).

**Known:** the face disappears at the first step of a shapeshift to a beast. Under some hats a corner of the hair shows in front of the ear.

## How peoples differ

No figure in `Layout` or `Frame` was changed for looks (PR 4): reach, hit places and how clothes are cut are what they were. `Parts::people` (`shared::body::People`) and `Parts::sex` (set by `Layout::of_gender`) only say which to draw. Neutral is halfway between man and woman throughout; shapeshifting draws neutral bodies.

- **Build** (`item_art/body/person/build.rs`): shares of the outline by people, times those by sex: breadth, front and back at hips, waist, chest and shoulders, the slope of the neck, arms, legs, and how deep the lines of the chest and spine are. A dwarf and a giant fill theirs, a goblin's and an elf's are carved well in. `skin/person.rs` adds a yoke from neck to shoulder, so the arms of slight ones join on. As the outline can't be left, shoulders stay a little square on everyone.
- **Face** (`face_shape/features.rs`, `features/`): `Features` has a jaw, `Bump`s pushing the measured face out or in round a direction (`bumps.rs`, with a man's and a woman's own), eyes (size, tilt, colours), brows, lips, ears (size, reach, out, up), tusks, hairline and beard. Each people's are in `peoples.rs`.
- **Stance** (`common::rig::Posture` on the `Rig`; each people's in `item_art/model/posture.rs`; laid over every pose by `animation/posture.rs`, `carry`): lean, knees, arms and elbows. An orc slouches, a goblin crouches, a dwarf's and a giant's arms are held off the body. Limbs busy with anything (`free`) go where they would, and the lean halves, or sitting would fold the hips more than clothes can. Only looks: nothing moves on the ground.
- **Halfling feet** (`foot/hairy.rs`): long, broad and hairy, only while nothing is on them.
- **To tune one**, change its row in those three places, draw sheets, and run `body/person/tests.rs` and `people_dressed_tests.rs`. Too much out shows as skin through a hood, collar or underclothes. Behind a closed helmet (`Ends::masked`) the face is pressed flat, or a goblin's nose came out through it.
- A woman never has a beard drawn, also when a kind's usual looks have one (dwarf women in the sheets did).

**Known:** dressed, the sexes look alike but for face and hair, since clothes keep one cut (owner's decision). A stooping people's feet tilt very slightly, as the skin shares points between shin and foot. A goblin's nose stands past a nasal bar, and an orc's tusks through a veil or half mask (PR 6).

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

**Known:** hose, trousers and boots a taur can never wear are still drawn hanging under it if put on by force, as the sheets do. A closed helmet does not go over a snout (`shared::wear`). Feathers on a birdfolk's arms come out through sleeves on purpose. The drider's and scorpion man's lower halves are still faceted.

## Taking sheets

An ignored test draws every people: a picture each, a bare man and woman and then seven sets of clothes and armour (`tests/people_sheets/sets.rs`), a row each, from the side, front, rear, three-quarters behind and in front, then at three moments of a walk. It needs no window:

`HOW_DEBUG_SHEETS=<folder> cargo test -p client --lib --features debug-api draw_people_sheets -- --ignored`

`HOW_DEBUG_SHEETS_ONLY=Human,Dwarf` draws only those, `HOW_DEBUG_SHEETS_BARE=true` only the bare rows, `HOW_DEBUG_SHEETS_WOMEN=true` the clothes on women, `HOW_DEBUG_SHEETS_TRUNK=true` knees to chin close up, `_LEGS` and `_HEADS` those, `_HANDS` and `_FEET` those with sets of their own (`people_sheets/ends.rs`: things held, gloves, footwear), `_HEADS` shows every way of wearing hair and a beard and one of each thing worn on a head or neck (`people_sheets/heads.rs`; `HOW_DEBUG_SHEETS_WORN=true` only the worn), `HOW_DEBUG_SHEETS_SITTING=true` sits them down where they would stand, and `HOW_DEBUG_SHEETS_SIDE=480` makes each drawing that many pixels across (300 otherwise). `numbers.txt` and `others.txt` are as for the animals: compare `others.txt` with the last to see nothing out of scope changed. The drawing itself is shared with the animals' (`tests/sheets/`).

`tests/people_dressed_tests.rs` tries every people in every set, standing, walking and sitting (and women standing), and fails if more than 4% of the skin (underwear counted) is out through what is worn (before PR 1 up to 19% was, in underclothes; now under 4%, most of it at necklines). It does the same for a human's, a goblin's, a dwarf's, an orc's and a giant's face in every hair, beard and head or neck piece (3%, over a bald head's own).

## Speed

Beast peoples (PR 5): the inn's main room (High, 1920 × 1200) takes 14.74 and 14.74 million graphics-card cycles a frame, against 14.12 and 14.10 before (two runs each, in turn, on the same base, the screen asleep): 4.5% more, about 0.3 ms at 2,500 MHz (5.9 ms against 5.6), in a room where about one patron in four is of these peoples. Triangles of a bare man / woman, before → after: kobold 5,146/5,382 → 6,328/6,464; lizardfolk 4,986/5,278 → 6,357/6,772; minotaur 5,426/5,676 → 6,805/7,289; birdfolk 5,042/5,574 → 6,963/7,370; centaur 9,454/9,876 → 9,790/10,212; drider 7,130/7,346 → 7,466/7,682; scorpion man 7,530/7,952 → 7,866/8,288. Building a centaur takes about 12 ms longer (42 against 28), the others about what they did.

Peoples (PR 4): the inn's main room (High, 1920 × 1200) takes 12.0 and 12.6 million graphics-card cycles a frame, against 12.3 and 12.3 before (two runs each, in turn, on the same base): no measurable change, and about 6.5 ms at the card's full 1890 MHz. Counted in cycles because the screen was asleep, which holds the game to 6 frames a second and the card's clock down, so plain milliseconds say nothing (`nvidia-smi`'s clock read with each `client.radiance`). Triangles of a bare man / woman, before → after: human 6,816/7,208 → 6,926/7,078; halfling 7,914/8,318 → 8,356/8,588; dwarf 7,258/7,682 → 7,426/7,144; elf 6,966/7,362 → 6,934/7,344; orc 6,932/7,328 → 7,014/7,362; goblin 6,050/6,414 → 6,080/6,310; giant 6,836/7,306 → 6,878/7,412.

Faces (PR 3): in the same room, 6.3 to 6.4 ms a frame against 6.0 to 6.1 before (two runs each, in turn; the patrons differ from run to run).

Hands and feet (PR 2) cost nothing that could be measured: in a full Way Inn's main room (High lighting, 1920 × 1200) the graphics card takes 6.5 ms a frame, 6.5 to 6.7 before: no measurable change. A bare human is 5,674 triangles (5,452 before); the most for any people but the furry-footed halfling is a centaur woman's 8,688.

After PR 1: A bare body takes 4,700 to 8,500 triangles (a halfling's curls 8,000 more), where it took 2,200 to 5,800. Building one takes about 8 ms the first time and little more than its clothes after, being remembered; before it was about 1.5 ms (all times: development builds, one after another, on a busy computer). In a full Way Inn (about 50 in sight, High lighting, 1920 × 1200) the graphics card took 5.2 ms a frame before and 6.3 after, of which about 0.9 is the bodies'.
