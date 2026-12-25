//! Which options show, how many rows fit, which is first, what each says, and
//! where the list goes.

use bevy::prelude::*;

use super::super::filter_list::matches_filter;
use super::parts::{Drawn, List, Row};
use super::{Dropdown, FOOTER, GAP, PANEL_EDGE, ROW, ROWS, drawn_words};

/// The options matching what has been typed, by index.
pub(super) fn on_show(options: &[String], filter: &str) -> Vec<usize> {
    (0..options.len())
        .filter(|&at| matches_filter(&options[at], filter))
        .collect()
}

/// How many rows a list of `count` options may draw at once in a window this
/// tall, `search_room` of it for a search box, and how tall that makes it:
/// with the line saying which are on show, if there are more.
pub(super) fn rows_that_fit(count: usize, search_room: f32, window: f32) -> (usize, f32) {
    let around = search_room + 2.0 * PANEL_EDGE + GAP;
    let tall = |rows: usize| rows as f32 * (ROW + GAP);
    let scrolled = around + FOOTER + GAP;
    let fit = ((window - scrolled) / (ROW + GAP)).floor().max(1.0) as usize;
    let fit = fit.min(ROWS);
    let count = count.max(1);
    let whole = around + tall(count);
    if count <= ROWS && whole <= window {
        (fit.max(count), whole)
    } else {
        (fit, scrolled + tall(fit))
    }
}

/// What an open list draws now.
pub(super) fn drawn_now(dropdown: &Dropdown, list: &List) -> Drawn {
    let shown = on_show(&dropdown.options, &list.filter);
    let count = shown.len();
    let on_screen = shown.into_iter().enumerate();
    let rows = on_screen
        .skip(list.first)
        .take(list.rows)
        .map(|(row, at)| Row {
            at,
            words: drawn_words(&dropdown.options[at]),
            greyed: dropdown.is_greyed(at),
            highlighted: list.highlight == Some(row),
            icon: dropdown.icons.get(at).cloned(),
        });
    Drawn {
        rows: rows.collect(),
        first: list.first,
        count,
    }
}

/// The first row to draw so that `highlight` shows, from `first`, among
/// `count`, with `rows` drawn at once.
pub(super) fn window_start(
    first: usize,
    highlight: Option<usize>,
    count: usize,
    rows: usize,
) -> usize {
    let most = count.saturating_sub(rows);
    let first = match highlight {
        Some(at) if at < first => at,
        Some(at) if at >= first + rows => at + 1 - rows,
        _ => first,
    };
    first.min(most)
}

/// Where a list goes under a button: on the screen, or above it if there is no
/// room below.
pub(super) fn list_corner(button: Rect, height: f32, width: f32, window: Vec2) -> Vec2 {
    let below = button.max.y + GAP;
    let y = if below + height <= window.y {
        below
    } else {
        (button.min.y - GAP - height).max(0.0)
    };
    Vec2::new(button.min.x.min(window.x - width).max(0.0), y)
}
