//! What dark gates say (endgame).

use shared::protocol::GateNews;

/// What `news` says, if it is worth a notice. A rune is never written here:
/// runes are drawn from their strokes, not a font.
pub(super) fn gate_words(news: &GateNews) -> Option<String> {
    Some(match news {
        GateNews::Dark => "This gate is dark".to_owned(),
        GateNews::Own {
            learnt: Some(_), ..
        } => "You learnt a new rune".to_owned(),
        GateNews::Own { .. } | GateNews::Near(_) => return None,
    })
}
