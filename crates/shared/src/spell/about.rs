//! What an effect does, for its tip on the Magic panel (crafting panels plan
//! PR 5), worded through `lang/en/craft.ftl`: what it does as itself and,
//! after a Void in its step, what it does reversed, named by the reversed
//! part's own noun (`spell.ftl`). Both come from `Part`, the same rule casting
//! uses, so the tip always matches what Void does.

use super::effect::Effect;
use super::part::Part;
use crate::lang::{Args, Lang};

/// "Fire: harms by fire, .... After a Void, Cold: harms by cold."
pub fn effect_about(effect: Effect, lang: &Lang) -> String {
    if effect == Effect::Void {
        return rendered(lang, "spell-effect-void", &Args::new());
    }
    let plain = Part::plain(effect);
    let reversed = Part::reversed(effect);
    let args = Args::new()
        .text("name", noun(plain, lang))
        .text("does", does(plain, lang));
    // An effect whose reversed part is itself has no opposite.
    if reversed.key() == plain.key() {
        return rendered(lang, "spell-effect-unchanged", &args);
    }
    let args = args
        .text("reversed", noun(reversed, lang))
        .text("reversed-does", does(reversed, lang));
    rendered(lang, "spell-effect-tip", &args)
}

/// The part's noun: "Fire", "Cold".
fn noun(part: Part, lang: &Lang) -> String {
    rendered(lang, &format!("spell-part-{}", part.key()), &Args::new())
}

/// What the part does: "harms by cold".
fn does(part: Part, lang: &Lang) -> String {
    rendered(lang, &format!("spell-does-{}", part.key()), &Args::new())
}

/// A message rendered, or as much of it as could be.
fn rendered(lang: &Lang, id: &str, args: &Args) -> String {
    lang.render(id, args).unwrap_or_else(|error| error.text)
}
