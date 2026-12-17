//! Pets' tricks on the client (companions plan PR 9): a pet's row in the
//! Companions panel choosing its trick (or none) from those it knows and a
//! trick to train in, with how far it has come; the bar while a session runs
//! (`TRAIN_SECONDS`, as the server times it), finished or called off by the
//! server's word; and the words of what a pet reports.

use shared::companion::training::TRAIN_SECONDS;
use shared::companion::{CompanionAsk, CompanionNews, Owned, Trick};
use shared::lang::Lang;

use crate::common::companions::OwnCompanions;
use crate::common::{ProgressAsk, ProgressFill};

/// The progress bar's key while training.
pub(super) const TRAIN_KEY: &str = "companion.train";

/// "none", or a trick's place in `Trick::ALL`, as a dropdown's value.
pub(super) fn trick_value(trick: Option<Trick>) -> String {
    let at = trick.and_then(|trick| Trick::ALL.iter().position(|&one| one == trick));
    at.map_or_else(|| "none".to_owned(), |at| at.to_string())
}

/// The trick a dropdown's value names: `Some(None)` for none.
pub(super) fn trick_of(value: &str) -> Option<Option<Trick>> {
    if value == "none" {
        return Some(None);
    }
    let at = value.parse::<usize>().ok()?;
    Trick::ALL.get(at).map(|&trick| Some(trick))
}

/// What a pet's trick dropdown offers: none, then every trick it knows.
pub(super) fn trick_options(one: &Owned) -> Vec<(String, String)> {
    let known =
        (one.companion.tricks.iter()).map(|&trick| (trick_value(Some(trick)), trick.name()));
    std::iter::once((trick_value(None), "No trick"))
        .chain(known)
        .map(|(value, words)| (value, words.to_owned()))
        .collect()
}

/// What a pet's Train dropdown offers: "Train..." (chosen at rest), then
/// every trick it doesn't know with how far it has come.
pub(super) fn train_options(one: &Owned) -> Vec<(String, String)> {
    let unknown = (Trick::ALL.iter()).filter(|&&trick| !one.companion.knows(trick));
    let lines = unknown.map(|&trick| {
        let done = one.companion.progress(trick);
        (
            trick_value(Some(trick)),
            format!("{} ({done}%)", trick.name()),
        )
    });
    std::iter::once(("train".to_owned(), "Train...".to_owned()))
        .chain(lines)
        .collect()
}

/// The bar a Train ask opens.
pub(super) fn train_bar(
    ask: &CompanionAsk,
    owned: &OwnCompanions,
    now: f64,
) -> Option<ProgressAsk> {
    let CompanionAsk::Train { who, trick } = ask else {
        return None;
    };
    let name = &owned.get(*who)?.companion.name;
    let words = format!("Training {name} to {}", trick.doing());
    Some(ProgressAsk::open(
        TRAIN_KEY,
        words,
        ProgressFill::timed(now, TRAIN_SECONDS as f64),
    ))
}

/// The bar's end on news: done when a session lands, called off when broken
/// off or refused.
pub(super) fn bar_end(news: &CompanionNews) -> Option<ProgressAsk> {
    use shared::companion::Trained;
    match news {
        CompanionNews::Trained {
            outcome: Trained::Interrupted,
            ..
        }
        | CompanionNews::Refused(_) => Some(ProgressAsk::Cancel(TRAIN_KEY.to_owned())),
        CompanionNews::Trained { .. } => Some(ProgressAsk::Finish(TRAIN_KEY.to_owned())),
        _ => None,
    }
}

/// What a session's end or a pet's report says, in `companion.ftl`'s words.
pub(super) fn trick_words(
    owned: &OwnCompanions,
    news: &CompanionNews,
    lang: &Lang,
) -> Option<String> {
    let name = |who| owned.get(who).map(|one: &Owned| one.companion.name.clone());
    match news {
        CompanionNews::Trained {
            who,
            trick,
            outcome,
        } => {
            let name = name(*who)?;
            Some(
                outcome
                    .text(&name, *trick, lang)
                    .unwrap_or_else(|_| outcome.key().to_owned()),
            )
        }
        CompanionNews::Report { who, report } => {
            let name = name(*who)?;
            Some(report.text(&name, lang).unwrap_or_else(|_| name.clone()))
        }
        _ => None,
    }
}

/// A trick's icon in the menu of choices.
pub(super) fn trick_icon(trick: Trick) -> &'static str {
    match trick {
        Trick::FetchCoins => "delapouite/two-coins",
        Trick::Scout => "delapouite/binoculars",
        Trick::Search => "delapouite/sniffing-dog",
        Trick::GuardSpot => "delapouite/watchtower",
    }
}
