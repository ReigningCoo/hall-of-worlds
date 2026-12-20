//! Saved Areas as RON text: written to be read and edited by hand.

use ron::ser::PrettyConfig;

use super::{AreaError, SavedArea};

/// How deep RON indents: levels' fields and their rows each on a line,
/// anything deeper (items, furniture, a mob) on one line of its own.
const DEPTH: usize = 4;

impl SavedArea {
    /// The area as RON text, the way its file is written.
    pub fn to_ron(&self) -> String {
        let pretty = PrettyConfig::default().depth_limit(DEPTH);
        ron::ser::to_string_pretty(self, pretty).expect("a saved area writes")
    }

    /// An area read from RON text (not yet checked: `check`).
    pub fn from_ron(text: &str) -> Result<Self, AreaError> {
        ron::from_str(text).map_err(|error| AreaError::area(format!("not readable: {error}")))
    }
}
