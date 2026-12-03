//! Furniture's eight model woods (`furniture::Wood`) and the trees' woods
//! (`material::WOODS`) a piece is made of: a placed piece is drawn in the
//! nearest model wood by heartwood colour, its item keeping the real one.

use super::super::Wood;
use crate::material::Material;

impl Wood {
    /// Every model wood.
    pub const ALL: [Self; 8] = [
        Self::Oak,
        Self::Walnut,
        Self::Ash,
        Self::Pine,
        Self::Elm,
        Self::Beech,
        Self::Cherry,
        Self::Ebony,
    ];

    /// The tree's wood it is.
    pub fn material(self) -> Material {
        match self {
            Self::Oak => Material::Oak,
            Self::Walnut => Material::Walnut,
            Self::Ash => Material::Ash,
            Self::Pine => Material::Pine,
            Self::Elm => Material::Elm,
            Self::Beech => Material::Beech,
            Self::Cherry => Material::Cherry,
            Self::Ebony => Material::Ebony,
        }
    }

    /// The model wood a piece of `wood` is drawn in: itself if a model wood,
    /// else the one whose heartwood is nearest in colour (oak for anything
    /// not a tree's wood).
    pub fn nearest(wood: Material) -> Self {
        let Some(tree) = wood.wood() else {
            return Self::Oak;
        };
        let apart = |model: Self| {
            let other = model.material().wood().map_or([0; 3], |w| w.heartwood);
            (tree.heartwood.iter().zip(other))
                .map(|(&a, b)| (a as i32 - b as i32).pow(2))
                .sum::<i32>()
        };
        (Self::ALL.into_iter())
            .min_by_key(|&model| apart(model))
            .unwrap_or(Self::Oak)
    }
}
