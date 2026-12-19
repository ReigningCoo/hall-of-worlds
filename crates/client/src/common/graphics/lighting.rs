//! Graphics › Lighting: how well radiance cascades (`radiance`), the only
//! light in sites, work it out. Each level is a set of sizes and passes the
//! `radiance` module reads.

use serde::{Deserialize, Deserializer, Serialize};

/// Whether this build runs as the Android or iOS app.
const ON_PHONE: bool = cfg!(any(target_os = "android", target_os = "ios"));

/// How finely light is worked out in sites, from fastest to best looking.
/// Low runs wherever the game does, phones and old browsers included.
#[derive(Serialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lighting {
    Low,
    Medium,
    High,
}

impl Default for Lighting {
    /// Phones start on Low, everything else on Medium (the Medium preset's).
    fn default() -> Self {
        if ON_PHONE { Self::Low } else { Self::Medium }
    }
}

impl Lighting {
    pub const ALL: [Self; 3] = [Self::Low, Self::Medium, Self::High];

    pub fn name(self) -> &'static str {
        match self {
            Self::Low => "Low",
            Self::Medium => "Medium",
            Self::High => "High",
        }
    }
}

/// Lighting as saved, older choices included: Cells and Radiance (from
/// before radiance became the only light) load as the default.
#[derive(Deserialize)]
enum Saved {
    Low,
    Medium,
    High,
    Cells,
    Radiance,
}

impl<'de> Deserialize<'de> for Lighting {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Ok(match Saved::deserialize(deserializer)? {
            Saved::Low => Self::Low,
            Saved::Medium => Self::Medium,
            Saved::High => Self::High,
            Saved::Cells | Saved::Radiance => Self::default(),
        })
    }
}

#[cfg(test)]
mod tests;
