//! Crediting Poly Haven's authors: every name on a texture the game ships,
//! once each, in order, written between two markers in each credits file.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

/// The files naming the authors, from the repository's root.
const FILES: [&str; 2] = ["crates/client/assets/ATTRIBUTION.md", "docs/credits.md"];
const START: &str = "<!-- polyhaven-authors -->";
const END: &str = "<!-- /polyhaven-authors -->";

/// Puts the authors between the markers in each file.
pub fn write(root: &Path, authors: &BTreeSet<String>) -> Result<(), String> {
    let names = listed(authors);
    for file in FILES {
        let path = root.join(file);
        let text = fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        let (Some(start), Some(end)) = (text.find(START), text.find(END)) else {
            return Err(format!("{}: no {START} ... {END}", path.display()));
        };
        let new = format!("{}{START}{names}{}", &text[..start], &text[end..]);
        if new != text {
            fs::write(&path, new).map_err(|e| format!("{}: {e}", path.display()))?;
        }
    }
    Ok(())
}

/// "A, B and C".
fn listed(authors: &BTreeSet<String>) -> String {
    let names: Vec<&str> = authors.iter().map(String::as_str).collect();
    match names.as_slice() {
        [] => String::new(),
        [one] => (*one).to_owned(),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
    }
}
