//! What dark gates say (endgame).

use shared::lang::{Args, Lang};
use shared::protocol::{GateNews, RelightNews};
use shared::tutorial::InnQuest;

use crate::quests::{inn_title, or_partly};

/// "New quest: The Broken Gates", as seeing a dark gate begins it.
pub(super) fn began_words(lang: &Lang, quest: InnQuest) -> String {
    let args = Args::new().text("title", inn_title(lang, quest));
    or_partly(lang.render("inn-quest-began", &args))
}

/// The inn's door tried with no gate on the Astrolabe.
const SHUT_IN: &str = "No such gate, so the last one is back";

/// What `news` says, if it is worth a notice. A rune is never written here:
/// runes are drawn from their strokes, not a font.
pub(super) fn gate_words(news: &GateNews) -> Option<String> {
    Some(match news {
        GateNews::Dark => "This gate is dark".to_owned(),
        GateNews::Own {
            learnt: Some(_), ..
        } => "You learnt a new rune".to_owned(),
        GateNews::Relight(RelightNews::Done) => "The gate is relit".to_owned(),
        GateNews::Relight(RelightNews::Stopped) => "Relighting stopped".to_owned(),
        GateNews::Relight(RelightNews::NotDark) => "No dark gate here".to_owned(),
        GateNews::ShutIn => SHUT_IN.to_owned(),
        GateNews::Own { .. }
        | GateNews::Near(_)
        | GateNews::Relight(_)
        | GateNews::Astrolabe(_)
        | GateNews::NoGate(_)
        | GateNews::Beyond(_)
        | GateNews::Unmoved => return None,
    })
}
