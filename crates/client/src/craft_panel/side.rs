//! The side column's shared workings: the count's buttons (`|<` `<` `>`
//! `>|`: once, one fewer, one more, as many as the ingredients allow), Start
//! (Stop while running) and Clear (greyed while running), and laying the
//! side below the steps once they are wider than the room beside them
//! (`widgets::SideBelow`): the panel grows taller instead.

use bevy::prelude::*;

use crate::dom::Dom;
use crate::widgets::SideBelow;

/// A count button pressed: `name` changes `count` (1 to `most`), saying
/// whether it was one. One fewer is fewer than shown (`show_buttons`), when
/// `most` has dropped below what was asked.
pub fn press_count(name: &str, count: &mut u32, most: u32) -> bool {
    *count = match name {
        "fewest" => 1,
        "fewer" => (*count).min(most).saturating_sub(1).max(1),
        "more" => (*count + 1).min(most),
        "most" => most,
        _ => return false,
    };
    true
}

/// Shows the panel in `form`'s count (`count`, at most `most`), Start or
/// Stop (Start greyed when `can_start` is false) and Clear, while `running`
/// or not.
pub fn show_buttons(
    dom: &mut Dom,
    form: &str,
    (count, most): (u32, u32),
    (running, can_start): (bool, bool),
) {
    let count = count.min(most);
    dom.set_text(&format!("{form}/count"), count.to_string());
    let start = format!("{form}/start");
    dom.set_text(&start, if running { "Stop" } else { "Start" });
    dom.set_flag(&start, "disabled", !running && !can_start);
    dom.set_flag(&format!("{form}/clear"), "disabled", running);
    for (button, off) in [
        ("fewest", count <= 1),
        ("fewer", count <= 1),
        ("more", count >= most),
        ("most", count >= most),
    ] {
        dom.set_flag(&format!("{form}/{button}"), "disabled", running || off);
    }
}

/// Lays `halves` out again for steps `wide` when that passes the room beside
/// the side, or the panel (`document`) is new; `laid` remembers the last.
pub fn fit_side(
    dom: &mut Dom,
    halves: &SideBelow,
    (document, wide): (Option<Entity>, f32),
    laid: &mut Option<(Entity, u32)>,
) {
    let Some(document) = document else {
        *laid = None;
        return;
    };
    let now = (document, if halves.below(wide) { wide as u32 } else { 0 });
    if *laid == Some(now) {
        return;
    }
    halves.place(dom, wide);
    *laid = Some(now);
}
