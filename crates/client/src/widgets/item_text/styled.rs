//! Writing in runs of their own colour and weight (a chat line: its time, a
//! bold coloured name, then the words), items and kinds of item among them as
//! `ItemText` shows them. Each run's spans carry `StyledRun`, so their owner can
//! tell which run the pointer is on (`TextLayoutInfo`'s runs name their spans).

use bevy::prelude::*;
use bevy::text::FontWeight;
use shared::item_text::{Piece, Token, pieces};

use super::{InlineHeight, spawn_inline_item};
use crate::widgets::TextSize;

/// One run of writing: its words (items and kinds written in as usual), their
/// colour, whether bold, and whether symbols come from the icon font.
#[derive(Clone, Debug, PartialEq)]
pub struct Run {
    pub text: String,
    pub colour: Color,
    pub bold: bool,
    pub icons: bool,
}

impl Run {
    /// Plain words in a colour.
    pub fn plain(text: impl Into<String>, colour: Color) -> Self {
        Self {
            text: text.into(),
            colour,
            bold: false,
            icons: false,
        }
    }
}

/// Writing to show in runs (component), on a `Text` whose own words are empty.
/// Change `0` to change it.
#[derive(Component, Clone, Debug, Default, PartialEq)]
pub struct StyledText(pub Vec<Run>);

/// On each span (and item) of a `StyledText`: which run it is part of.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct StyledRun(pub usize);

/// A `Text` showing these runs at this size, its items a line tall.
pub fn styled_text(runs: Vec<Run>, size: TextSize) -> impl Bundle {
    let height = InlineHeight(crate::widgets::text_box::line_height(size));
    (
        Text::new(""),
        size.font(),
        StyledText(runs),
        height,
        TextLayout::default(),
    )
}

/// The font of a run, from the text's own.
fn font_of(run: &Run, font: &TextFont) -> TextFont {
    let mut font = font.clone();
    if run.bold {
        font = font.with_font_weight(FontWeight::BOLD);
    }
    if run.icons {
        font.font = crate::fonts::with_icons();
    }
    font
}

pub(in crate::widgets) fn show_styled_texts(
    mut commands: Commands,
    texts: Query<(Entity, &StyledText, &TextFont, &InlineHeight), Changed<StyledText>>,
) {
    for (entity, text, font, height) in &texts {
        let mut shown = commands.entity(entity);
        shown.despawn_related::<Children>();
        shown.with_children(|spans| {
            let mut index = 0;
            for (at, run) in text.0.iter().enumerate() {
                let (font, colour) = (font_of(run, font), TextColor(run.colour));
                for piece in pieces(&run.text) {
                    let token = match piece {
                        Piece::Text(words) => {
                            let span = TextSpan::new(words);
                            spans.spawn((span, font.clone(), colour, StyledRun(at)));
                            continue;
                        }
                        Piece::Item(id) => Token::Item(id),
                        Piece::Kind(kind) => Token::Kind(kind),
                    };
                    spawn_inline_item(spans, (&token, index), height.0, StyledRun(at));
                    index += 1;
                }
            }
        });
    }
}
