//! How much of a blow's harm a piece takes off, per damage type: its material
//! (up to 25%) and quality (up to 25%) added, at most 50%, then shaped by how it
//! is made (owner, 2026-11-29). All numbers are first guesses.

use crate::armour::Construction;
use crate::combat::DamageType;
use crate::item::Quality;
use crate::material::Material;

/// The most a material gives, per mille: 25%.
pub const MATERIAL_MOST: u32 = 250;
/// The most quality gives, per mille: 25%.
pub const QUALITY_MOST: u32 = 250;

/// Per mille of each damage type's harm taken off: 300 is −30%.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Reduction {
    pub cut: u32,
    pub stab: u32,
    pub blunt: u32,
}

impl Reduction {
    pub const NONE: Self = Self::new(0, 0, 0);

    pub const fn new(cut: u32, stab: u32, blunt: u32) -> Self {
        Self { cut, stab, blunt }
    }

    /// What a piece made this way, of this, at this quality takes off: material
    /// and quality added, times the construction's `profile`.
    pub fn of(construction: Construction, material: Material, quality: Option<Quality>) -> Self {
        let base = material_share(material) + quality_share(quality);
        let shape = profile(construction);
        Self::new(
            base * shape.cut / 1000,
            base * shape.stab / 1000,
            base * shape.blunt / 1000,
        )
    }

    pub fn of_type(self, kind: DamageType) -> u32 {
        match kind {
            DamageType::Cut => self.cut,
            DamageType::Stab => self.stab,
            DamageType::Blunt => self.blunt,
        }
    }

    /// Times a factor per mille: how well it works for its wearer
    /// (`requirement::effectiveness`, "Working at N%").
    pub fn scaled(self, factor: u32) -> Self {
        let times = |amount: u32| amount * factor.min(1000) / 1000;
        Self::new(times(self.cut), times(self.stab), times(self.blunt))
    }
}

/// What a material gives, per mille, at most `MATERIAL_MOST`: the best metals
/// most, then steel, hard leathers and horn, quilted cloth, soft stuff least.
pub fn material_share(material: Material) -> u32 {
    use Material as M;
    match material {
        M::Adamantine => 250,
        M::Mithril | M::DragonScale => 240,
        M::Steel => 200,
        M::Iron => 165,
        M::Bronze | M::HardenedLeather => 150,
        M::Chitin => 160,
        M::Horn | M::Silk => 140,
        M::BuffLeather | M::Linen => 130,
        M::Rawhide | M::Bone | M::Felt => 120,
        M::Brass | M::Cotton | M::Hemp | M::Ramie | M::Rattan => 110,
        M::Leather | M::Wool => 100,
        M::Copper | M::Haircloth => 90,
        M::Silver => 80,
        M::Suede | M::Cork => 70,
        M::Gold | M::Fur | M::Coir => 60,
        M::Straw => 40,
        M::Grass => 30,
        // Woods (slats), and anything else.
        _ if material.wood().is_some() || material == M::Wood => 100,
        _ => 50,
    }
}

/// What quality gives, per mille, at most `QUALITY_MOST`: none at Poor, 5% at
/// Common (or none given), 4% more a step to Artifact's 25%.
pub fn quality_share(quality: Option<Quality>) -> u32 {
    match quality.unwrap_or_default() {
        Quality::Poor => 0,
        Quality::Common => 50,
        Quality::Uncommon => 90,
        Quality::Rare => 130,
        Quality::Epic => 170,
        Quality::Legendary => 210,
        Quality::Artifact => QUALITY_MOST,
    }
}

/// How a construction shapes material and quality's share per damage type, per
/// mille (never over 1000, so nothing passes 50%). Plate the strongest against
/// everything, more than it would be (owner: fluffed for play), though blunt
/// loses less to it than cut, by the shock, until injuries exist; mail turns
/// edges but not points or blows; padding is best against blunt.
pub fn profile(construction: Construction) -> Reduction {
    use Construction as C;
    match construction {
        C::Plate => Reduction::new(1000, 950, 800),
        C::Mirror => Reduction::new(950, 850, 750),
        C::PlatesInCloth => Reduction::new(900, 850, 700),
        C::Laminar => Reduction::new(900, 800, 650),
        C::MailAndPlate => Reduction::new(900, 750, 600),
        C::Lamellar => Reduction::new(850, 750, 600),
        C::Splint => Reduction::new(850, 700, 600),
        // Scales lift to a thrust from below.
        C::Scale => Reduction::new(850, 600, 600),
        C::Mail => Reduction::new(900, 450, 350),
        C::RingMail => Reduction::new(650, 350, 350),
        C::Leather => Reduction::new(650, 500, 500),
        C::Woven => Reduction::new(600, 500, 500),
        C::Padded => Reduction::new(500, 450, 750),
    }
}
