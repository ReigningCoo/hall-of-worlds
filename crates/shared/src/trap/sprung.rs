//! What each device does when it goes off (traps plan PR 2), as data the
//! server acts on: whom it holds, the harm it does, bleeding, slowing, a fall,
//! a cloud, a noise, fire. Harm is in thousandths of Health before the trap's
//! quality (`harm_of`). Numbers are Claude's first guesses, for the owner to
//! check in play.

use super::Device;
use crate::combat::DamageType;
use crate::ranged::Tangle;

/// The harm a trap does, rolled between `least` and `most` thousandths of
/// Health and scaled by its quality.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Harm {
    pub least: u32,
    pub most: u32,
    pub kind: TrapHarm,
}

/// What kind of harm: a blow's type, met by armour, or fire, past it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrapHarm {
    Damage(DamageType),
    Fire,
}

/// Everything a device does to whoever set it off (and, with `area`, to
/// everyone round it).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sprung {
    /// Held until struggled free (snares, jaws, nets) or climbed out of (a
    /// pit): `hold::breaks_free`, `hold::climbs_out`; knocked down for a time.
    pub holds: Option<Tangle>,
    /// Harm on going off; a pit's and a trapdoor's from the fall.
    pub harm: Option<Harm>,
    /// More harm, a spiked pit's spikes.
    pub spikes: Option<Harm>,
    /// May leave a bleeding wound (`bleed_per_mille`).
    pub bleeds: bool,
    /// Slows for a time after (percent, milliseconds).
    pub slows: Option<(i32, u64)>,
    /// Drops to the level below.
    pub drops: bool,
    /// Shoots its arrows from its wall at whoever set it off.
    pub shoots: bool,
    /// Leaves a cloud of spores breathed in (`fungus::handling`).
    pub cloud: bool,
    /// A loud noise (`noise::Source::Trap`).
    pub noise: bool,
    /// Burns where it lies for a while (`BURN_SECONDS`).
    pub burns: bool,
    /// Reaches this many cells round its own (a net, a cloud, an explosion).
    pub area: u8,
}

const fn harm(least: u32, most: u32, damage: DamageType) -> Option<Harm> {
    Some(Harm {
        least,
        most,
        kind: TrapHarm::Damage(damage),
    })
}

impl Device {
    /// What it does when it goes off.
    pub const fn sprung(self) -> Sprung {
        use DamageType::{Blunt, Cut, Stab};
        let none = Sprung {
            holds: None,
            harm: None,
            spikes: None,
            bleeds: false,
            slows: None,
            drops: false,
            shoots: false,
            cloud: false,
            noise: false,
            burns: false,
            area: 0,
        };
        match self {
            Self::Snare => Sprung {
                holds: Some(Tangle::Snared),
                ..none
            },
            Self::JawTrap => Sprung {
                holds: Some(Tangle::Snared),
                harm: harm(2_000, 4_000, Cut),
                bleeds: true,
                ..none
            },
            Self::Pit { spikes } => Sprung {
                holds: Some(Tangle::InPit),
                harm: harm(1_000, 4_000, Blunt),
                spikes: if spikes {
                    harm(2_000, 5_000, Stab)
                } else {
                    None
                },
                bleeds: spikes,
                ..none
            },
            Self::Spikes => Sprung {
                harm: harm(2_000, 5_000, Stab),
                bleeds: true,
                slows: Some((30, 5_000)),
                ..none
            },
            Self::Caltrops => Sprung {
                harm: harm(300, 1_000, Stab),
                slows: Some((40, 6_000)),
                ..none
            },
            Self::ArrowTrap => Sprung {
                shoots: true,
                ..none
            },
            Self::Flaming(_) => Sprung {
                harm: Some(Harm {
                    least: 6_000,
                    most: 10_000,
                    kind: TrapHarm::Fire,
                }),
                burns: true,
                area: 1,
                ..none
            },
            Self::Net => Sprung {
                holds: Some(Tangle::Netted),
                area: 1,
                ..none
            },
            Self::Deadfall => Sprung {
                holds: Some(Tangle::Tripped),
                harm: harm(3_000, 6_000, Blunt),
                ..none
            },
            Self::Trapdoor => Sprung {
                harm: harm(2_000, 6_000, Blunt),
                drops: true,
                ..none
            },
            Self::Gas => Sprung {
                cloud: true,
                area: 1,
                ..none
            },
            Self::Alarm => Sprung {
                noise: true,
                ..none
            },
            Self::Needle => Sprung {
                harm: harm(100, 300, Stab),
                ..none
            },
        }
    }
}
