//! An item's description in its popup: for kinds with one in `item.ftl`
//! (`about-<kind>`, such as `about-dwarven-bread`), a line under its name; a
//! cask's or vessel's says how much it holds too, and whether it is sealed (a
//! cask's drink and clocks: `cask.rs`); a
//! full bottle's how good the bottle itself is; a
//! yeast's when each in the stack next needs feeding (`yeast.rs`); cooked
//! food's foods, diet labels and rest (`food.rs`); last, whether it is The Way
//! Inn's own, or the deposit the inn pays back for it.

use shared::item::{Item, ItemKind, OfInn};
use shared::lang::{Args, Lang};
use shared::pour::Held;

use crate::common::{coins_words, written};

/// What the language files say of this kind of item, if anything. A stack's
/// is its top's.
pub(super) fn about(item: &Item, lang: &Lang) -> Option<String> {
    let lines: Vec<String> = (what_it_is(item, lang).into_iter())
        .chain(of_inn(item.top(), lang))
        .collect();
    (!lines.is_empty()).then(|| lines.join("\n"))
}

/// Whether it is The Way Inn's own (`shared::item::OfInn`), or what the inn
/// pays back for it.
fn of_inn(item: &Item, lang: &Lang) -> Option<String> {
    let say = |id: &str, args: Args| Some(written(lang.render(id, &args)));
    match item.inn {
        OfInn { own: true, .. } => say("item-inns", Args::new()),
        OfInn { drink: true, .. } => say("item-inns-drink", Args::new()),
        OfInn { deposit, .. } => {
            let price = coins_words(u64::from(deposit?));
            say("item-deposit", Args::new().text("price", price))
        }
    }
}

/// `about` without whose it is.
fn what_it_is(item: &Item, lang: &Lang) -> Option<String> {
    let id = about_id(item.top().kind);
    let about = lang
        .has(&id)
        .then(|| written(lang.render(&id, &Args::new())));
    let more = in_bottle(item.top(), lang)
        .or_else(|| holds(item.top(), lang))
        .map(|holds| match super::cask::cask_lines(item.top(), lang) {
            Some(cask) => format!(
                "{holds}
{cask}"
            ),
            None => holds,
        })
        .or_else(|| super::yeast::yeast_lines(item, lang))
        .or_else(|| super::food::food_lines(item, lang));
    let Some(holds) = more else {
        return about;
    };
    Some(match about {
        Some(about) => format!("{about}\n{holds}"),
        None => holds,
    })
}

/// A full bottle's own quality (owner, 2026-12-24: it is a thing of its own,
/// kept when emptied; an empty one's colours its name), and what `holds`
/// says of it: "In a Common bottle".
fn in_bottle(item: &Item, lang: &Lang) -> Option<String> {
    let bottle = item.bottle().filter(|bottle| !bottle.is_empty())?;
    let args = Args::new().text("quality", format!("{:?}", bottle.quality));
    let own = written(lang.render("item-in-bottle", &args));
    Some(match holds(item, lang) {
        Some(holds) => format!("{own}\n{holds}"),
        None => own,
    })
}

/// How much a cask or vessel holds of how much, and whether it is sealed:
/// "Holds 19.5 L of 20 L, opened"; how many scrolls a bottle of Ink writes.
fn holds(item: &Item, lang: &Lang) -> Option<String> {
    if let Some(left) = item.ink_left() {
        let args = Args::new().count("count", i64::from(left));
        return Some(written(lang.render("item-ink-left", &args)));
    }
    if item.bottle().is_some_and(|bottle| bottle.sealed) {
        return Some(written(lang.render("item-sealed-bottle", &Args::new())));
    }
    let (most, sealed) = match (item.cask(), item.vessel()) {
        (Some(cask), _) => (cask.most_ml(), (!cask.is_empty()).then_some(!cask.opened)),
        (_, Some(vessel)) => (vessel.vessel.most_ml(), Some(vessel.sealed)),
        _ => return None,
    };
    let held = Held::of(item)?;
    let args = Args::new()
        .text("amount", amount(held.ml))
        .text("most", amount(most));
    let holds = written(lang.render("item-holds", &args));
    let state = match sealed {
        Some(true) => "item-sealed",
        Some(false) if held.ml > 0 => "item-opened",
        _ => return Some(holds),
    };
    Some(format!(
        "{holds}, {}",
        written(lang.render(state, &Args::new()))
    ))
}

/// Millilitres as people say them: "250 ml" under a litre, else "19.5 L".
pub(super) fn amount(ml: u32) -> String {
    if ml < 1000 {
        return format!("{ml} ml");
    }
    let litres = format!("{:.2}", f64::from(ml) / 1000.0);
    let litres = litres.trim_end_matches('0').trim_end_matches('.');
    format!("{litres} L")
}

/// `about-` and the kind's name in kebab case: `about-dwarven-bread`.
pub(super) fn about_id(kind: ItemKind) -> String {
    let mut id = String::from("about");
    for letter in format!("{kind:?}").chars() {
        if letter.is_uppercase() {
            id.push('-');
        }
        id.push(letter.to_ascii_lowercase());
    }
    id
}

#[cfg(test)]
mod tests;
