//! The colours a creature's body is drawn in, from how it looks.

use bevy::prelude::*;
use shared::body::Layout;
use shared::creature::CreatureKind;
use shared::gender::Gender;
use shared::sheet::{Appearance, DragonColours, Marks};

use super::body::arthropods;

/// Skin (or coat), a taur's lower body's coat, feathers, hair, and an animal's mane and
/// tail hair, as red, green and blue from 0 to 255.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Colours {
    pub skin: [u8; 3],
    pub coat: [u8; 3],
    pub feathers: [u8; 3],
    pub hair: [u8; 3],
    /// A darker shade of the coat, as horses' manes and tails often are.
    pub mane: [u8; 3],
    /// Markings over the skin (or coat), if it has any.
    pub marks: Option<Marks>,
    /// A dragon's own, for all of it beyond its hide.
    pub dragon: Option<DragonColours>,
    /// Which sex's build and face a people is drawn with; a woman's plain underwear has
    /// a top as well as shorts.
    pub sex: Gender,
}

impl Colours {
    /// A plain body, as a tailor's dummy, with white feathers so wings show apart from
    /// the arms.
    pub const PLAIN: Self = Self {
        skin: [199, 184, 163],
        coat: [199, 184, 163],
        feathers: [242, 242, 238],
        hair: [92, 62, 40],
        mane: darker([199, 184, 163]),
        marks: None,
        dragon: None,
        sex: Gender::Neutral,
    };

    /// Whether its underwear has a top.
    pub(super) fn top(&self) -> bool {
        self.sex == Gender::Female
    }

    /// A creature of this kind looking like this: plain where it has no choice. A body
    /// covered in feathers alone (a bird's) is drawn in its feathers' colour; wings
    /// with no feathers (a bat's) in its coat's, darker.
    pub fn of(kind: CreatureKind, appearance: &Appearance) -> Self {
        let skin = appearance
            .skin(kind)
            .or_else(|| appearance.feathers(kind))
            .unwrap_or(Self::PLAIN.skin);
        let coat = appearance.coat(kind).unwrap_or(skin);
        // An insect's or its like, or only the lower half of a drider or a scorpion man.
        let shelled = Layout::of(kind).filter(arthropods::is_arthropod);
        let (skin, coat) = match shelled.map(|layout| layout.upper.is_some()) {
            Some(true) => (skin, arthropods::shining(coat)),
            Some(false) => (arthropods::shining(skin), arthropods::shining(coat)),
            None => (skin, coat),
        };
        Self {
            skin,
            coat,
            mane: darker(coat),
            // A bat's leather wings: its coat, darker; a dragon's in colours of their own.
            feathers: (appearance.feathers(kind))
                .or_else(|| appearance.dragon(kind).map(|_| PAINTED))
                .or_else(|| appearance.coat(kind).map(darker))
                .unwrap_or(Self::PLAIN.feathers),
            hair: appearance.hair_colour(kind).unwrap_or(Self::PLAIN.hair),
            marks: appearance.marks(kind),
            dragon: appearance.dragon(kind),
            sex: Gender::Neutral,
        }
    }
}

/// Bare red skin: a comb, wattles, a snood, caruncles.
pub(super) const FLESH: [u8; 3] = [190, 44, 38];

/// For a piece whose triangles have colours of their own, which this lets through.
pub(super) const PAINTED: [u8; 3] = [255; 3];

/// A darker shade of a coat, for its long hair.
pub(super) const fn darker(rgb: [u8; 3]) -> [u8; 3] {
    const fn shade(value: u8) -> u8 {
        (value as u16 * 2 / 5) as u8
    }
    [shade(rgb[0]), shade(rgb[1]), shade(rgb[2])]
}

/// How much of what is behind a body of jelly (an ooze's, a slime's) shows
/// through it: its colour's share, of 1.
const JELLY_ALPHA: f32 = 0.7;

/// A body of jelly's material (Bestiary plan PR 14): see-through, glossy.
pub(super) fn jelly(rgb: [u8; 3]) -> StandardMaterial {
    StandardMaterial {
        base_color: Color::srgba_u8(rgb[0], rgb[1], rgb[2], (JELLY_ALPHA * 255.0) as u8),
        perceptual_roughness: 0.25,
        reflectance: 0.6,
        alpha_mode: AlphaMode::Blend,
        ..default()
    }
}

/// A material in one of these colours, as bodies are drawn.
pub(super) fn material(rgb: [u8; 3]) -> StandardMaterial {
    StandardMaterial {
        base_color: Color::srgb_u8(rgb[0], rgb[1], rgb[2]),
        perceptual_roughness: 0.8,
        ..default()
    }
}
