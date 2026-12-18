//! A hireling's work for the player (companions' home plan PR 11), said as
//! notices: on its way, each run begun, what it cooked or mended, done, or
//! why it stopped; the other crafts' runs (PR 12a) as what was made (`CompanionNews::Work`, `Worked`; `companion.ftl`).

use shared::companion::{CompanionNews, Worked, Working};
use shared::lang::{Args, Lang};
use shared::protocol::{Cooked, Leathered, Smithed, Tailored, Woodworked};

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
            Worked::Woodworked(_)
            | Worked::Smithed(_)
            | Worked::Leathered(_)
            | Worked::Tailored(_) => {
                let (key, args) = craft_words(worked)?;
                (who, key, args)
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

/// What a run of Woodwork, Smithing, Leatherwork or Tailoring made.
fn craft_words(worked: &Worked) -> Option<(&'static str, Args)> {
    let made = |count: u32, name: &str| {
        let made = format!("{count} × {name}");
        Some(("companion-work-made", Args::new().text("made", made)))
    };
    match worked {
        Worked::Woodworked(Woodworked::Processed { blank, pieces, .. }) => {
            made(*pieces, blank.word())
        }
        Worked::Woodworked(Woodworked::Made { kind, count, .. })
        | Worked::Leathered(Leathered::Made { kind, count, .. })
        | Worked::Tailored(Tailored::Made { kind, count, .. }) => made(*count, kind.def().name),
        Worked::Smithed(Smithed::Made { kind, .. }) => made(1, kind.def().name),
        Worked::Smithed(Smithed::QuenchFailed) => {
            Some(("companion-work-quench-failed", Args::new()))
        }
        Worked::Leathered(Leathered::Soaking { .. }) => {
            Some(("companion-work-soaking", Args::new()))
        }
        Worked::Woodworked(Woodworked::Failed)
        | Worked::Smithed(Smithed::Failed)
        | Worked::Leathered(Leathered::Failed)
        | Worked::Tailored(Tailored::Failed) => Some(("companion-work-failed", Args::new())),
        _ => None,
    }
}
