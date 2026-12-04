//! Gems' hardness (jewellery plan PR 1, from the research), for cutting
//! them: which abrasive cuts a stone, and how slowly (the rules, PR 2).

use super::Material;

/// A gem's hardness on Mohs' scale, in tenths: the softest and hardest
/// stones of it (garnets range from 6 to 7.5).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Hardness {
    pub least: u8,
    pub most: u8,
}

impl Material {
    /// Its hardness, for gems only (and the abrasives: emery is corundum, 9;
    /// diamond dust 10). Amethyst and citrine 7, garnet 6 to 7.5, onyx and
    /// peridot 6.5 to 7, aquamarine and emerald 7.5 to 8, topaz 8, ruby and
    /// sapphire 9, diamond 10.
    pub fn hardness(self) -> Option<Hardness> {
        let (least, most) = match self {
            Self::Amethyst | Self::Citrine => (70, 70),
            Self::Garnet => (60, 75),
            Self::Onyx | Self::Peridot => (65, 70),
            Self::Aquamarine | Self::Emerald => (75, 80),
            Self::Topaz => (80, 80),
            Self::Ruby | Self::Sapphire | Self::Emery => (90, 90),
            Self::Diamond | Self::DiamondDust => (100, 100),
            _ => return None,
        };
        Some(Hardness { least, most })
    }
}
