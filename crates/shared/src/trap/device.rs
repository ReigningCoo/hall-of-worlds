//! `Device`: every kind of trap, each with its built-in trigger, where it can
//! be set and what it is like as an item. Weights and cells are first guesses.

use serde::{Deserialize, Serialize};

use super::{Mount, Trigger};

/// What a flaming trap's ground is soaked with.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Fuel {
    Oil,
    Pitch,
}

/// A kind of trap.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Device {
    /// A cord holding the creature until it breaks free; the animal trap.
    Snare,
    /// Steel jaws (Smithing): holds like a snare and cuts.
    JawTrap,
    /// Kept in until climbed out of, with harm from the fall; generated only
    /// until there is digging.
    Pit { spikes: bool },
    /// Harm on stepping (bleeding), then slowed for a short time.
    Spikes,
    /// Spikes scattered by hand: seen, slowing.
    Caltrops,
    /// Arrows shot from a point on a wall at whoever set it off.
    ArrowTrap,
    /// Oil or pitch on the ground, exploding and burning when fire reaches it.
    Flaming(Fuel),
    /// Falls from above, tangling everyone in an area.
    Net,
    /// Falling rocks or a log: one blunt hit and a knockdown.
    Deadfall,
    /// Drops the creature to the level below.
    Trapdoor,
    /// A cloud of spores, breathed in (`fungus::handling`).
    Gas,
    /// A bell and string: a loud noise and nothing else.
    Alarm,
    /// A poisoned needle in a door's or chest's lock.
    Needle,
}

/// What a device is once set off.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Reset {
    /// Spent until set again by hand.
    Spent,
    /// Ready again by itself.
    Itself,
    /// Ready while it has arrows left.
    Ammo,
    /// Never spent (caltrops, an open pit).
    Stays,
}

impl Device {
    pub const ALL: [Self; 15] = [
        Self::Snare,
        Self::JawTrap,
        Self::Pit { spikes: false },
        Self::Pit { spikes: true },
        Self::Spikes,
        Self::Caltrops,
        Self::ArrowTrap,
        Self::Flaming(Fuel::Oil),
        Self::Flaming(Fuel::Pitch),
        Self::Net,
        Self::Deadfall,
        Self::Trapdoor,
        Self::Gas,
        Self::Alarm,
        Self::Needle,
    ];

    pub const fn name(self) -> &'static str {
        match self {
            Self::Snare => "Snare",
            Self::JawTrap => "Jaw Trap",
            Self::Pit { spikes: false } => "Pit",
            Self::Pit { spikes: true } => "Spiked Pit",
            Self::Spikes => "Spike Trap",
            Self::Caltrops => "Caltrops",
            Self::ArrowTrap => "Arrow Trap",
            Self::Flaming(Fuel::Oil) => "Oil Trap",
            Self::Flaming(Fuel::Pitch) => "Pitch Trap",
            Self::Net => "Net Trap",
            Self::Deadfall => "Deadfall",
            Self::Trapdoor => "Trapdoor",
            Self::Gas => "Gas Trap",
            Self::Alarm => "Alarm",
            Self::Needle => "Needle Trap",
        }
    }

    /// Where it can be set.
    pub const fn mounts(self) -> &'static [Mount] {
        use Mount::*;
        match self {
            Self::ArrowTrap => &[Wall, Door, Chest],
            Self::Gas | Self::Alarm => &[Ground, Door, Chest],
            Self::Needle => &[Door, Chest],
            _ => &[Ground],
        }
    }

    /// Its built-in trigger where it is set: on a door or chest, opening it.
    pub const fn trigger(self, mount: Mount) -> Trigger {
        match (self, mount) {
            (_, Mount::Door | Mount::Chest) => Trigger::Open,
            (Self::Flaming(_), _) => Trigger::Fire,
            (Self::Alarm | Self::Net | Self::Deadfall, _) => Trigger::Line,
            _ => Trigger::Step,
        }
    }

    /// The least a creature must weigh to set it off by stepping in, in
    /// grams (a rat doesn't set off a pit); 0 for other triggers but a line's.
    pub const fn least_grams(self, mount: Mount) -> u32 {
        match self.trigger(mount) {
            Trigger::Open | Trigger::Fire => 0,
            Trigger::Line => 1_000,
            Trigger::Step => match self {
                Self::Snare | Self::Caltrops => 500,
                Self::JawTrap => 2_000,
                Self::Spikes => 5_000,
                Self::Pit { .. } | Self::Trapdoor => 20_000,
                _ => 10_000,
            },
        }
    }
}
