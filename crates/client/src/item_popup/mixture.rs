//! What a made thing does, as far as the character recognises it (crafting
//! panels plan PR 5): a potion's effects when drunk, an ointment's (or a
//! tincture's) when rubbed on, worded with how long they last by quality and
//! Health or Mana "at once"; a paste's or powder's doses ("Strength +4").
//! An effect is shown only when the character knows it on some herb or
//! fungus (`alchemy::seen_on_item`), else "?", as a herb's unknown effects.

use shared::alchemy::{Known, Seen, seen_on_item};
use shared::bonus::{Source, Stat as BonusStat};
use shared::brewing::{applied, drunk, duration_ticks, on_skin, quality};
use shared::fungus::Fungi;
use shared::herb::{Herbs, Stat};
use shared::item::{Item, Quality};
use shared::lang::{Args, Lang};
use shared::potion::{Contents, Dose};
use shared::vitals::Vital;

use super::herb::HerbWords;
use crate::common::{effect_lines, stat_words, written};

/// How the doses of a made thing work.
enum Use {
    /// Drunk from a bottle of this quality.
    Drunk(Quality),
    /// Rubbed on: a share of each dose, lasting by the whole's own quality.
    OnSkin(Quality),
    /// Not used by itself: only what it holds.
    Held,
}

/// A popup's lines for a potion, ointment, tincture, paste or powder (its
/// stack's top), in place of its bonuses; `None` for anything else.
pub(super) fn mixture_words(
    item: &Item,
    known: Known,
    herbs: &Herbs,
    lang: &Lang,
) -> Option<HerbWords> {
    let top = item.top();
    let (contents, way) = if let Some(bottle) = top.bottle().filter(|b| b.is_potion()) {
        let made = top.quality.unwrap_or(Quality::Common);
        (bottle.contents(), Use::Drunk(made))
    } else if let Some(form) = top.ointment() {
        (&form.contents, Use::OnSkin(quality(&form.contents)))
    } else {
        let form = top.paste().or_else(|| top.powder())?;
        (&form.contents, Use::Held)
    };
    let seen = seen_on_item(contents, known, herbs, Fungi::built_in());
    let mut effects: Vec<String> = Vec::new();
    for seen in seen {
        match seen {
            Seen::Known(dose) => effects.extend(dose_lines(dose, &way, lang)),
            Seen::Unknown => {
                effects.push(written(lang.render("herb-effect-unknown", &Args::new())))
            }
        }
    }
    Some(HerbWords {
        name: top.name().to_owned(),
        part: None,
        effects,
    })
}

/// What one dose does used this way.
fn dose_lines(dose: Dose, way: &Use, lang: &Lang) -> Vec<String> {
    let one = Contents::new([dose]);
    let done = match *way {
        Use::Drunk(made) => {
            let drunk = drunk(&one, made, 0);
            (drunk.effects.into_iter().next(), drunk.vitals)
        }
        Use::OnSkin(made) => {
            let skin = applied(
                &on_skin(&one),
                made,
                duration_ticks(made),
                Source::Ointment,
                0,
            );
            (skin.effect, skin.vitals)
        }
        Use::Held => return vec![held_line(dose, lang)],
    };
    let (effect, vitals) = done;
    let mut lines: Vec<String> = effect.iter().flat_map(|e| effect_lines(e, lang)).collect();
    for (vital, milli) in vitals {
        let args = Args::new()
            .text("amount", signed(milli / 1000))
            .text("stat", stat_words(BonusStat::Restore(vital), lang));
        lines.push(written(lang.render("item-at-once", &args)));
    }
    // Known but doing nothing this way (Darkvision reaching no cells): say so.
    if lines.is_empty() {
        let args = Args::new().text("line", held_line(dose, lang));
        lines.push(written(lang.render("item-dose-nothing", &args)));
    }
    lines
}

/// "Strength +4", "Health −2".
pub(super) fn held_line(dose: Dose, lang: &Lang) -> String {
    let stat = match dose.stat {
        Stat::Health => BonusStat::Restore(Vital::Health),
        Stat::Mana => BonusStat::Restore(Vital::Mana),
        stat => match stat.attribute() {
            Some(attribute) => BonusStat::Attribute(attribute),
            // Darkvision's stat words are its cells: its own name instead.
            None => return dose_words(stat.name(), dose, lang),
        },
    };
    dose_words(&stat_words(stat, lang), dose, lang)
}

/// "Darkvision +2".
fn dose_words(stat: &str, dose: Dose, lang: &Lang) -> String {
    let args = Args::new()
        .text("stat", stat)
        .text("amount", signed(i32::from(dose.step)));
    written(lang.render("item-dose", &args))
}

/// "+4", "−2".
fn signed(amount: i32) -> String {
    let sign = if amount < 0 { "\u{2212}" } else { "+" };
    format!("{sign}{}", amount.unsigned_abs())
}

#[cfg(test)]
mod tests;
