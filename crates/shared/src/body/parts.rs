//! What a body has beyond a person's: snouts, ears, horns, tails, the kind of feet and
//! wings. Shapes are chosen from a few kinds; sizes are numbers, in millimetres at a
//! person's scale as everything on a frame is, so one body can later turn into another
//! by changing the numbers.

mod feet;
mod people;

pub use feet::{Feet, Toes};
pub use people::People;

use crate::gender::Gender;

/// The front of the face.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Snout {
    /// A person's face.
    Flat,
    /// Rounded and blunt, as a bull's or a dog's.
    Muzzle,
    /// Long and tapering, as a lizard's.
    Long,
    /// A bird's, hard and pointed.
    Beak,
    /// A duck's or a goose's: broad, flat and rounded at the tip.
    Bill,
    /// A bird of prey's or a crow's: deep at the base and hooked down at the
    /// tip (Bestiary plan PR 18).
    Hooked,
}

/// Horns on the head.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Horns {
    None,
    /// Short and swept back, as a goat's or a kobold's.
    Back,
    /// Out to the sides and curving up, as a bull's.
    Bull,
    /// Long, out to the sides and sweeping up at the tips, slender: a highland
    /// cow's.
    Upturned,
    /// Out to the sides, then curving forwards, thick: a highland bull's.
    Forward,
    /// Coiled back, down and round beside the face, ridged: a ram's.
    Spiral,
    /// Long, out to the sides and sweeping back in a crescent, the tips rising a
    /// little: a water buffalo's.
    Sweep,
    /// One horn, from the front of the head curving up and forwards: a
    /// rhinoceros beetle's.
    Beetle,
}

/// The shape of the ears, however long they are (`Parts::ears`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Ears {
    /// Pointed, swept out and up beside the head, as an elf's.
    Swept,
    /// Pointed and upright on top of the head, as a wolf's or a horse's.
    Upright,
    /// Broad, out to the sides and a little down, under any horns, as a cow's.
    Sideways,
    /// Hanging down beside the head, as a hound's.
    Dropped,
    /// Long, narrow and upright, a little apart: a donkey's or a rabbit's.
    Long,
    /// Short and rounded, set wide on the skull: a bear's or a big cat's.
    Round,
}

/// The shape of a tail, however long it is (`Parts::tail`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Tail {
    /// Tapering evenly, as a horse's dock or a lizard's.
    Plain,
    /// Thick with fur its whole length and hanging, as a wolf's.
    Bushy,
    /// Thin its whole length, as a cow's (its switch is tail hair).
    Thin,
    /// Thin and short, in a curl, as a pig's.
    Curled,
    /// Thin, with a tuft at its end, as a lion's.
    Tufted,
    /// Long and furred evenly, hanging low and curling up at the tip, as a
    /// leopard's or a tiger's.
    Cat,
    /// Thick at the root as the hips and trailing straight back along the
    /// ground, tapering, as a crocodile's or a monitor's.
    Reptile,
    /// A bird's tail feathers spread upright in a fan, as a displaying turkey's.
    Fan,
    /// A bird's long tail feathers arching up and back and falling, as a cock's
    /// sickles.
    Sickle,
}

/// A body of jelly, if it is one (Bestiary plan PR 14).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Jelly {
    None,
    /// Standing in a tall column, slumping and rising as it moves: an ooze's.
    Column,
    /// Spread in a low puddle, rippling as it moves: a slime's.
    Puddle,
}

/// Wings, if any.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Wings {
    None,
    /// The arms are wings: feathers along them, hands at their tips.
    Arms,
    /// A bird's wings, folded along its sides.
    Folded,
    /// A bat's wings: bare leather stretched over long fingers, folded along
    /// its sides at rest (Bestiary plan PR 18).
    Leather,
}

impl Wings {
    /// Wings of its own folded along its sides, beating as it flies: a bird's
    /// or a bat's (not arms that are wings).
    pub fn folding(self) -> bool {
        matches!(self, Wings::Folded | Wings::Leather)
    }
}

/// What covers a trunk beyond its plain coat (`Parts::coat_length`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Coat {
    /// Nothing beyond the coat's colour.
    Smooth,
    /// Thick wool in lumps over the trunk and the tops of the legs, as a sheep's.
    Fleece,
    /// Long hair hanging from the flanks and belly nearly to the ground, as a
    /// yak's skirt.
    Skirt,
    /// Long hair hanging this far from the underside of the neck, as a reindeer's.
    Ruff,
    /// A domed shell over the trunk, flat underneath, rising this far over the
    /// back: a tortoise's.
    Shell,
    /// Two hard wing cases over the abdomen, meeting down the middle of the
    /// back, rising this far over it: a beetle's.
    WingCases,
}

/// Everything a body has beyond a person's. Lengths are how far each reaches out from
/// the body, 0 for none.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Parts {
    /// Whose build, face and stance it is drawn with, and which sex's: only for looks,
    /// no figure differs by them.
    pub people: People,
    pub sex: Gender,
    pub snout: Snout,
    pub snout_length: i32,
    /// Ears reaching this far beyond a person's, in this shape.
    pub ears: i32,
    pub ear_shape: Ears,
    pub horns: Horns,
    pub horn_length: i32,
    /// Tusks up from the lower jaw.
    pub tusks: i32,
    /// A tail this long, from the base of the back (or the end of the abdomen).
    pub tail: i32,
    pub tail_shape: Tail,
    /// Whether the tail curls up over the back to a sting, as a scorpion's.
    pub sting: bool,
    /// A separate rear body this long behind the hips, as a spider's or a scorpion's.
    pub abdomen: i32,
    pub feet: Feet,
    /// How many digits each hand of a body with hands has, its thumb among them: half
    /// the fingers its kind has (`BodyDef::fingers`), as a test checks.
    pub digits: u8,
    /// Which hooves an animal with `Feet::Hooves` has: only how they are drawn.
    pub toes: Toes,
    /// Legs sprawling out at the sides, elbows and knees out and the feet
    /// planted wide, the belly low: a crocodile's, a lizard's or a
    /// tortoise's (`beasts/build.rs`'s sprawled legs).
    pub sprawl: bool,
    /// A long limbless trunk lying along the ground, moving in waves along
    /// it: a snake's (`beasts/serpent.rs`, Bestiary plan PR 13).
    pub slither: bool,
    /// A body of jelly with no head or limbs, wobbling as it moves: an
    /// ooze's column or a slime's puddle (`beasts/mass.rs`, Bestiary plan PR 14).
    pub jelly: Jelly,
    /// Hovering clear of the ground with nothing under it, its body a ball
    /// round one great eye: a floating eye's (`beasts/orb.rs`, Bestiary plan PR 16).
    pub floating: bool,
    /// A fish's fins: one along the back, a pair behind the head and an
    /// upright tail fin (`beasts/fish.rs`, Bestiary plan PR 19).
    pub fins: bool,
    pub wings: Wings,
    /// A mane along the top of the neck, hanging this far down its sides, as a
    /// horse's.
    pub mane: i32,
    /// Long hair hanging this far from the tail: a horse's whole tail, a cow's switch.
    pub tail_hair: i32,
    /// A fold of skin hanging this far below the throat, as a cow's.
    pub dewlap: i32,
    /// An udder this big under the belly, between the hind legs.
    pub udder: i32,
    /// A comb this tall on top of the head, as a hen's.
    pub comb: i32,
    /// Long shaggy hair over the brow and eyes, hanging this far, as a highland
    /// cow's.
    pub fringe: i32,
    /// Antlers this long, up and back from the skull, with this many tines on each
    /// (none, 0, for a spike): a reindeer's.
    pub antlers: i32,
    pub tines: i32,
    /// This many humps (one or two) along the back, each this tall: a camel's.
    pub humps: i32,
    pub hump: i32,
    /// Where a single hump stands, in thousandths of the back from the hips to the
    /// shoulders: 0 for the middle (a dromedary's), more for one over the shoulders
    /// (a yak's).
    pub hump_along: i32,
    /// A tuft of hair hanging this far from the chin, as a goat's.
    pub beard: i32,
    /// Wattles this long hanging under the beak, as a cock's or a turkey's.
    pub wattles: i32,
    /// A fleshy snood this long hanging from the forehead over the beak, as a
    /// turkey's.
    pub snood: i32,
    /// Knobbly red skin this thick over the face and round the bill's base, as a
    /// Muscovy drake's or a turkey's head.
    pub caruncles: i32,
    /// A knob this tall on top of the bill's base, as a Chinese gander's or a
    /// Muscovy drake's.
    pub knob: i32,
    /// Spurs this long on the backs of a bird's shanks, as a cock's or a tom
    /// turkey's.
    pub spurs: i32,
    /// The coat's shape, and how thick a fleece is or how far a skirt hangs.
    pub coat_shape: Coat,
    pub coat_length: i32,
    /// Mandibles this long, out in front of the head, as an ant's.
    pub mandibles: i32,
    /// Antennae this long, up and forwards from the head, as an ant's.
    pub antennae: i32,
    /// Fangs this long, hanging down and curving in under the front of the head,
    /// as a spider's.
    pub fangs: i32,
    /// Pincers this long, reaching forwards from beside the head on jointed arms,
    /// as a scorpion's.
    pub pincers: i32,
}

/// A person: nothing more.
pub const NONE: Parts = Parts {
    people: People::Human,
    sex: Gender::Neutral,
    snout: Snout::Flat,
    snout_length: 0,
    ears: 0,
    ear_shape: Ears::Swept,
    horns: Horns::None,
    horn_length: 0,
    tusks: 0,
    tail: 0,
    tail_shape: Tail::Plain,
    sting: false,
    abdomen: 0,
    feet: Feet::Plantigrade,
    digits: 5,
    toes: Toes::Two,
    sprawl: false,
    slither: false,
    jelly: Jelly::None,
    floating: false,
    fins: false,
    wings: Wings::None,
    mane: 0,
    tail_hair: 0,
    dewlap: 0,
    udder: 0,
    comb: 0,
    fringe: 0,
    antlers: 0,
    tines: 0,
    humps: 0,
    hump: 0,
    hump_along: 0,
    beard: 0,
    wattles: 0,
    snood: 0,
    caruncles: 0,
    knob: 0,
    spurs: 0,
    coat_shape: Coat::Smooth,
    coat_length: 0,
    mandibles: 0,
    antennae: 0,
    fangs: 0,
    pincers: 0,
};
