//! Why a companion ask came to nothing, worded by the client from
//! `companion.ftl`.

use serde::{Deserialize, Serialize};

/// Why an ask about companions was refused.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum CompanionRefusal {
    /// Animals allows no more pets with you.
    TooManyPets { most: u8 },
    /// Leading allows no more hirelings with you.
    TooManyHirelings { most: u8 },
    /// No more companions with you than a group's size.
    TooManyWithYou { most: u8 },
    /// The group's slots (players, invites and hirelings) are full.
    GroupFull { size: u8 },
    /// That companion isn't the player's.
    NotYours,
    /// Only hirelings have scripts and toggles.
    NotHireling,
    /// That name can't be used.
    BadName,
}

impl CompanionRefusal {
    /// Every kind, with sample values (tests).
    pub const SAMPLES: [Self; 7] = [
        Self::TooManyPets { most: 1 },
        Self::TooManyHirelings { most: 2 },
        Self::TooManyWithYou { most: 6 },
        Self::GroupFull { size: 6 },
        Self::NotYours,
        Self::NotHireling,
        Self::BadName,
    ];

    /// Its message in `companion.ftl`.
    pub fn key(&self) -> &'static str {
        match self {
            Self::TooManyPets { .. } => "companion-too-many-pets",
            Self::TooManyHirelings { .. } => "companion-too-many-hirelings",
            Self::TooManyWithYou { .. } => "companion-too-many-with-you",
            Self::GroupFull { .. } => "companion-group-full",
            Self::NotYours => "companion-not-yours",
            Self::NotHireling => "companion-not-hireling",
            Self::BadName => "companion-bad-name",
        }
    }

    /// Its values by name, as the message uses them.
    pub fn args(&self) -> Vec<(String, String)> {
        match self {
            Self::TooManyPets { most }
            | Self::TooManyHirelings { most }
            | Self::TooManyWithYou { most } => vec![("most".into(), most.to_string())],
            Self::GroupFull { size } => vec![("size".into(), size.to_string())],
            _ => Vec::new(),
        }
    }
}
