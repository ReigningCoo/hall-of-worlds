//! Dragons' colours (dragons plan): each colour a kind may have is one set of values
//! (`DragonColours`) for its hide, belly, bands, crest, horns, claws and eyes, chosen by
//! its coat (`Trait::CoatColour`). Every kind wears them over the same models and
//! markings, so a colour is added or changed here alone. Saved by place, so new ones go
//! at the end.

use super::Appearance;
use super::looks::{Choice, colour};
use super::markings::{Face, Marks, marked, marks};
use crate::creature::CreatureKind;

/// One dragon's colours, each red, green and blue from 0 to 255.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct DragonColours {
    pub hide: [u8; 3],
    /// Its underside, when its markings show it paler.
    pub belly: [u8; 3],
    /// Bands or spots over its back.
    pub bands: [u8; 3],
    /// The skin of its wings.
    pub wings: [u8; 3],
    /// The spines along its back.
    pub crest: [u8; 3],
    /// Its horns, at the root and at the tip.
    pub horns: [[u8; 3]; 2],
    pub claws: [u8; 3],
    pub eyes: [u8; 3],
}

const RED: DragonColours = DragonColours {
    hide: [136, 40, 30],
    belly: [206, 150, 92],
    bands: [62, 20, 20],
    wings: [150, 66, 40],
    crest: [74, 22, 22],
    horns: [[176, 156, 122], [72, 56, 46]],
    claws: [36, 30, 28],
    eyes: [236, 176, 40],
};

const GREEN: DragonColours = DragonColours {
    hide: [62, 98, 48],
    belly: [186, 184, 122],
    bands: [28, 48, 30],
    wings: [112, 122, 62],
    crest: [34, 60, 40],
    horns: [[150, 136, 104], [70, 60, 44]],
    claws: [48, 42, 32],
    eyes: [226, 148, 36],
};

const BROWN: DragonColours = DragonColours {
    hide: [112, 78, 48],
    belly: [204, 176, 128],
    bands: [54, 36, 26],
    wings: [136, 98, 62],
    crest: [66, 42, 28],
    horns: [[168, 148, 112], [84, 68, 50]],
    claws: [54, 44, 34],
    eyes: [206, 190, 66],
};

const GREY: DragonColours = DragonColours {
    hide: [104, 108, 112],
    belly: [184, 184, 176],
    bands: [48, 52, 58],
    wings: [118, 122, 130],
    crest: [54, 60, 70],
    horns: [[70, 70, 72], [26, 26, 30]],
    claws: [30, 30, 34],
    eyes: [150, 206, 214],
};

const BLACK: DragonColours = DragonColours {
    hide: [44, 44, 50],
    belly: [104, 100, 104],
    bands: [20, 20, 24],
    wings: [74, 58, 78],
    crest: [24, 24, 28],
    horns: [[92, 88, 84], [30, 28, 28]],
    claws: [22, 20, 20],
    eyes: [190, 220, 70],
};

const WHITE: DragonColours = DragonColours {
    hide: [204, 208, 210],
    belly: [236, 234, 226],
    bands: [150, 162, 174],
    wings: [176, 190, 204],
    crest: [140, 158, 178],
    horns: [[120, 126, 134], [58, 62, 70]],
    claws: [70, 72, 78],
    eyes: [96, 170, 220],
};

const BLUE: DragonColours = DragonColours {
    hide: [46, 74, 122],
    belly: [158, 172, 178],
    bands: [24, 36, 70],
    wings: [86, 116, 158],
    crest: [28, 44, 88],
    horns: [[150, 150, 146], [64, 66, 72]],
    claws: [40, 42, 48],
    eyes: [240, 200, 80],
};

const GOLD: DragonColours = DragonColours {
    hide: [186, 142, 54],
    belly: [234, 210, 148],
    bands: [124, 84, 30],
    wings: [206, 160, 82],
    crest: [136, 92, 34],
    horns: [[230, 216, 180], [120, 92, 54]],
    claws: [84, 66, 42],
    eyes: [120, 200, 150],
};

const BRONZE: DragonColours = DragonColours {
    hide: [122, 92, 54],
    belly: [188, 164, 112],
    bands: [66, 52, 34],
    wings: [92, 112, 92],
    crest: [70, 88, 72],
    horns: [[148, 134, 104], [66, 58, 46]],
    claws: [56, 48, 36],
    eyes: [130, 216, 190],
};

const COPPER: DragonColours = DragonColours {
    hide: [158, 84, 54],
    belly: [216, 164, 122],
    bands: [92, 44, 30],
    wings: [182, 112, 78],
    crest: [74, 112, 96],
    horns: [[176, 148, 120], [82, 60, 48]],
    claws: [58, 44, 36],
    eyes: [110, 210, 200],
};

/// A colour's name and its values.
type Named = (&'static str, DragonColours);

const DRAKE: &[Named] = &[
    ("Red", RED),
    ("Green", GREEN),
    ("Brown", BROWN),
    ("Grey", GREY),
];

/// A wyrm's.
const WYRM: &[Named] = &[
    ("Green", GREEN),
    ("Grey", GREY),
    ("Black", BLACK),
    ("Gold", GOLD),
];

/// A wyvern's.
const WYVERN: &[Named] = &[
    ("Green", GREEN),
    ("Brown", BROWN),
    ("Grey", GREY),
    ("Red", RED),
];

const DRAGON: &[Named] = &[
    ("Red", RED),
    ("Green", GREEN),
    ("Black", BLACK),
    ("White", WHITE),
    ("Blue", BLUE),
    ("Gold", GOLD),
    ("Bronze", BRONZE),
    ("Copper", COPPER),
];

/// A kind's colours as the choices of its coat, the same names and hides.
const fn coats<const N: usize>(colours: &[Named]) -> [Choice; N] {
    let mut coats = [colour("", [0; 3]); N];
    let mut at = 0;
    while at < N {
        coats[at] = colour(colours[at].0, colours[at].1.hide);
        at += 1;
    }
    coats
}

const DRAKE_COAT: &[Choice] = &coats::<{ DRAKE.len() }>(DRAKE);
const WYRM_COAT: &[Choice] = &coats::<{ WYRM.len() }>(WYRM);
const WYVERN_COAT: &[Choice] = &coats::<{ WYVERN.len() }>(WYVERN);
const DRAGON_COAT: &[Choice] = &coats::<{ DRAGON.len() }>(DRAGON);

/// Every kind's, in the colours it is wearing (`worn`): these are only stand-ins.
const MARKS: &[Choice] = &[
    marked("Pale belly", marks([0; 3], true, Face::Bare)),
    marked(
        "Dark bands",
        Marks {
            stripes: true,
            ..marks([0; 3], false, Face::Bare)
        },
    ),
    marked(
        "Dark spots",
        Marks {
            spots: true,
            ..marks([0; 3], false, Face::Bare)
        },
    ),
];

/// The colours a kind may have, or `None` for one that isn't a dragon.
fn colours(kind: CreatureKind) -> Option<&'static [Named]> {
    match kind {
        CreatureKind::Dragon => Some(DRAGON),
        CreatureKind::Drake => Some(DRAKE),
        CreatureKind::Wyrm => Some(WYRM),
        CreatureKind::Wyvern => Some(WYVERN),
        _ => None,
    }
}

/// A dragon's coats, or `None` for any other kind.
pub(super) fn dragon_coat(kind: CreatureKind) -> Option<&'static [Choice]> {
    match kind {
        CreatureKind::Dragon => Some(DRAGON_COAT),
        CreatureKind::Drake => Some(DRAKE_COAT),
        CreatureKind::Wyrm => Some(WYRM_COAT),
        CreatureKind::Wyvern => Some(WYVERN_COAT),
        _ => None,
    }
}

/// A dragon's markings, or `None` for any other kind.
pub(super) fn dragon_markings(kind: CreatureKind) -> Option<&'static [Choice]> {
    colours(kind).map(|_| MARKS)
}

impl DragonColours {
    /// Markings in these colours: a belly in its own, anything else in the bands'.
    pub(super) fn worn(&self, marks: Marks) -> Marks {
        let colour = if marks.belly { self.belly } else { self.bands };
        Marks { colour, ..marks }
    }
}

impl Appearance {
    /// A dragon's colours; `None` for any other kind.
    pub fn dragon(&self, kind: CreatureKind) -> Option<DragonColours> {
        let chosen = self.0.get(&super::Trait::CoatColour).copied().unwrap_or(0);
        let (_, colours) = colours(kind)?.get(usize::from(chosen))?;
        Some(*colours)
    }
}

#[cfg(test)]
mod tests;
