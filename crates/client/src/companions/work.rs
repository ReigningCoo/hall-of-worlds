//! A hireling's work for the player (companions' home plan PR 11), said as
//! notices: on its way, each run begun, what it cooked or mended, done, or
//! why it stopped (`CompanionNews::Work`, `Worked`; `companion.ftl`).

use shared::companion::{CompanionNews, Worked, Working};
use shared::lang::{Args, Lang};
use shared::protocol::Cooked;

use crate::common::companions::OwnCompanions;

/// What to say of a hireling's work, if anything.
pub(super) fn work_words(
    owned: &OwnCompanions,
    news: &CompanionNews,
    lang: &Lang,
) -> Option<String> {
    let (who, key, args) = match news {
        CompanionNews::Work { who, doing } => match doing.as_ref()? {
            Working::Going(_) => (who, "companion-work-going", Args::new()),
            Working::At { seconds, left, .. } => {
                let args = (Args::new())
                    .text("seconds", seconds.to_string())
                    .text("left", left.to_string());
                (who, "companion-work-at", args)
            }
        },
        CompanionNews::Worked { who, worked } => match worked {
            Worked::Cooked(Cooked::Failed) => (who, "companion-work-cooked-failed", Args::new()),
            Worked::Cooked(Cooked::Made { kind, count, .. }) => {
                let made = format!("{count} × {}", kind.def().name);
                (who, "companion-work-cooked", Args::new().text("made", made))
            }
            Worked::Repaired { now, yours, .. } => {
                let key = match yours {
                    true => "companion-work-repaired-yours",
                    false => "companion-work-repaired",
                };
                let percent = (now / 100).to_string();
                (who, key, Args::new().text("percent", percent))
            }
            Worked::Done(_) => (who, "companion-work-done", Args::new()),
            Worked::Stopped(why) => (who, why.key(), Args::new()),
        },
        _ => return None,
    };
    let name = (owned.owned.iter())
        .find(|one| one.companion.id == *who)
        .map_or("Your hireling", |one| one.companion.name.as_str());
    lang.render(key, &args.text("name", name)).ok()
}
