//! `Organ`: the shape an organ is drawn in, from its key in `parts.ron`
//! (owner, 2026-12-15: parts look like what was taken out). Soft organs are
//! drawn by `offal.rs`, hollow ones by `insides.rs`, hard bits by `bits.rs`;
//! anything unknown (an old item's testicles) is a plain organ.

use super::super::herb::kit::Kit;
use super::shapes::{lump, paint};
use super::{Paints, bits, insides, offal};

/// The shape of an organ.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Organ {
    Liver,
    FoieGras,
    Heart,
    Kidneys,
    Tongue,
    Brain,
    Sweetbreads,
    Tripe,
    RennetStomach,
    Gizzard,
    Bile,
    Gallstone,
    Bezoar,
    Marrow,
    OsCordis,
    Wishbone,
    ShoulderBlade,
    AntlerVelvet,
    ScentGlands,
    Thyroid,
    Cockscomb,
    Lungs,
    Bladder,
    Intestines,
    /// Anything else: a plain dark red lump.
    Plain,
}

/// Each organ's key in `parts.ron`. Blood is bottled, never a part drawn
/// here, so it is the plain organ.
const KEYS: [(&str, Organ); 24] = [
    ("liver", Organ::Liver),
    ("foie_gras", Organ::FoieGras),
    ("heart", Organ::Heart),
    ("kidneys", Organ::Kidneys),
    ("tongue", Organ::Tongue),
    ("brain", Organ::Brain),
    ("sweetbreads", Organ::Sweetbreads),
    ("tripe", Organ::Tripe),
    ("rennet_stomach", Organ::RennetStomach),
    ("gizzard", Organ::Gizzard),
    ("bile", Organ::Bile),
    ("gallstone", Organ::Gallstone),
    ("bezoar", Organ::Bezoar),
    ("marrow", Organ::Marrow),
    ("os_cordis", Organ::OsCordis),
    ("wishbone", Organ::Wishbone),
    ("shoulder_blade", Organ::ShoulderBlade),
    ("antler_velvet", Organ::AntlerVelvet),
    ("scent_glands", Organ::ScentGlands),
    ("thyroid", Organ::Thyroid),
    ("cockscomb", Organ::Cockscomb),
    ("lungs", Organ::Lungs),
    ("bladder", Organ::Bladder),
    ("intestines", Organ::Intestines),
];

impl Organ {
    /// The organ with this key, or `None` for one not drawn on its own.
    pub fn of_key(key: &str) -> Option<Self> {
        KEYS.iter()
            .find(|(name, _)| *name == key)
            .map(|&(_, organ)| organ)
    }
}

/// Draws an organ.
pub(super) fn draw(kit: &mut Kit, paints: &Paints, organ: Organ) {
    if !offal::draw(kit, organ) && !insides::draw(kit, organ) && !bits::draw(kit, paints, organ) {
        plain(kit);
    }
}

/// A plain organ: a dark red rounded lump with a smaller one beside it.
fn plain(kit: &mut Kit) {
    let red = paint(kit, (120, 36, 38), true);
    lump(kit, &red, [-0.2, 0.0, 0.0], [0.7, 0.3, 0.45], 0.2);
    lump(kit, &red, [0.55, 0.0, 0.1], [0.4, 0.24, 0.3], -0.3);
}
