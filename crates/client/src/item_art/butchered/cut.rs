//! `Cut`: the shape a cut of meat is drawn in, picked from its name by a
//! keyword (owner, 2026-12-15: drawn by cut shape).

use shared::livestock::Class;

/// The shape of a cut of meat.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Cut {
    /// A leg on the bone: a haunch, leg, ham, round.
    Leg,
    /// A rack of ribs, bones in a row.
    Rack,
    /// A shoulder or chuck, its blade bone showing.
    Shoulder,
    /// Rounds of neck, each with its bone in the middle.
    Neck,
    /// A shank or foreleg: meat round a long bone.
    Shank,
    /// Belly or brisket: a slab in layers of meat and fat.
    Belly,
    /// A boneless joint tied with string: rump, loin, hump, saddle.
    Joint,
    /// A steak or chop.
    Steak,
    /// Two feet: trotters, a bear's paw.
    Trotters,
    /// A heap of scraps: trimmings, mince, stewing meat, brood.
    Scraps,
    /// A bird's breast.
    Breast,
    /// A bird's leg or thigh.
    BirdLeg,
    /// A bird's wing.
    Wing,
    /// A plucked bird, whole or its frame.
    Bird,
    /// A fish fillet or steak.
    Fillet,
    /// A tail in its skin: a crocodile's, an eel's.
    Tail,
    /// Anything else: a plain slab with a bone.
    Slab,
}

/// Keywords for mammals' cuts, in the order they are tried: "ribeye" is a
/// steak before it is ribs, "foreleg" a shank before it is a leg.
const MAMMAL: [(&[&str], Cut); 11] = [
    (
        &[
            "trimming", "offcut", "minced", "diced", "stewing", "brood", "pupae",
        ],
        Cut::Scraps,
    ),
    (&["trotter", "paw"], Cut::Trotters),
    (
        &["ribeye", "steak", "chop", "noisette", "t-bone", "cheek"],
        Cut::Steak,
    ),
    (&["rib", "rack"], Cut::Rack),
    (&["shank", "foreleg", "shin", "hock", "heel"], Cut::Shank),
    (&["neck", "scrag", "collar"], Cut::Neck),
    (&["shoulder", "chuck", "blade"], Cut::Shoulder),
    (
        &["belly", "brisket", "flank", "breast", "skirt"],
        Cut::Belly,
    ),
    (
        &["haunch", "leg", "ham", "round", "topside", "silverside"],
        Cut::Leg,
    ),
    (
        &[
            "rump",
            "loin",
            "hump",
            "sirloin",
            "saddle",
            "backstrap",
            "fillet",
            "teaubriand",
            "chump",
        ],
        Cut::Joint,
    ),
    (&["tail"], Cut::Tail),
];

/// Birds' cuts: what is not breast, leg or wing is the bird or its frame.
const BIRD: [(&[&str], Cut); 3] = [
    (&["breast", "supreme", "magret", "crown"], Cut::Breast),
    (&["leg", "thigh", "drumstick", "oyster"], Cut::BirdLeg),
    (&["wing"], Cut::Wing),
];

impl Cut {
    /// The cut a name (as taken, any case) is drawn as, for an animal of this
    /// class.
    pub fn of_name(name: &str, class: Class) -> Self {
        let name = name.to_lowercase();
        let found = |table: &[(&[&str], Cut)]| {
            table
                .iter()
                .find(|(words, _)| words.iter().any(|word| name.contains(word)))
                .map(|&(_, cut)| cut)
        };
        match class {
            Class::Insect => Self::Scraps,
            Class::Bird => found(&BIRD).unwrap_or(Self::Bird),
            Class::Fish if name.contains("tail") => Self::Tail,
            Class::Fish => Self::Fillet,
            Class::Reptile if name.contains("fillet") => Self::Fillet,
            _ => found(&MAMMAL).unwrap_or(Self::Slab),
        }
    }
}
