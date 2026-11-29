//! The Name box: the player's own name for what is designed, or empty for
//! the automatic one, which shows in grey.

use crate::dom::Dom;

/// Puts `value` in the panel's Name box, with `automatic` in grey under it
/// while it is empty.
pub fn show_name_box(dom: &mut Dom, form: &str, value: &str, automatic: &str) {
    let id = format!("{form}/name_box");
    dom.set(&id, "value", value);
    dom.set(&id, "placeholder", automatic);
}
