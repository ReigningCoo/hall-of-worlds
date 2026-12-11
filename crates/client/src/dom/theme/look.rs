//! How one kind of element looks: an entry in the theme's table.

use bevy::prelude::*;

use crate::widgets::TextSize;

/// How one kind of element looks. What is `None` is as its parent's.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Look {
    pub text: Option<TextSize>,
    pub colour: Option<Color>,
    /// The room round it: top, right, bottom, left. Multiples of 4.
    pub margin: [f32; 4],
    /// Between the things flowing along inside it.
    pub gap: f32,
    pub background: Option<Color>,
    /// A progress bar's colours, empty and full, if not the theme's.
    pub bar: Option<(Color, Color)>,
    /// A tooltip's box: its edge, the room inside it and its shadow.
    pub tip: bool,
    /// Its writing falls back to the icon font for symbols.
    pub icons: bool,
    /// Its writing is bold (`strong`), and so is what is in it.
    pub bold: bool,
}
