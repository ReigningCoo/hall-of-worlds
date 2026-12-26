//! What an item's popup shows: its name in its quality's colour, its
//! description if it has one, a weapon's damage (`weapon.rs`), a ranged
//! weapon's draw (`ranged.rs`), armour's figures and cover (`armour.rs`), anything about where it is, a line for each
//! bonus, a set item's set (`set.rs`), the size it was made in when not the
//! viewer's, what it asks of its wearer (what the viewer falls short of as a
//! warning), what a key remembers
//! (with the runes of the planet it was found on, if not this one), its
//! weight with its value beside it (`value.rs`), and for staff with debug tools its id with a copy button
//! (`copy.rs`).

use super::about::about;
use super::armour::armour_lines;
use super::condition::condition_line;
use super::herb::HerbWords;
use super::needs::{Viewer, need_lines};
use super::open::{FORM, ItemPopups};
use super::ranged::ranged_lines;
use super::set::{set_lines, show_set};
use super::size::size_line;
use super::value::{show_value, value_pieces};
use super::weapon::weapon_lines;
use super::words::bonus_lines;
use crate::common::{NO_QUALITY_NAME, Wording, quality_colour, written};
use crate::dom::{Dom, Template};
use crate::html;
use crate::widgets::{Pointed, TextSize, UiId, weight_words};
use bevy::prelude::*;
use shared::creature::Size;
use shared::id::Id;
use shared::item::Item;
use shared::lang::{Args, Lang};

/// The popup: `name` is filled with the name in its colour once built; the
/// rest are set as it opens, long words wrapping at 300 pixels.
pub(super) static ITEM_POPUP: Template = html!(
    "item_popup",
    r#"
<form id="item_popup">
  <popup id="box" hover>
    <canvas id="name" margin-right="20"/>
    <canvas id="condition" hidden/>
    <p id="about" max-width="300" hidden>.</p>
    <p id="damage" max-width="300" hidden>.</p>
    <p id="notes" max-width="300" hidden>.</p>
    <p id="bonuses" max-width="300" hidden>.</p>
    <div id="set" class="tight" hidden/>
    <template id="set_line"><p id="set_line" max-width="300"/></template>
    <template id="set_off"><p id="set_off" class="off" max-width="300"/></template>
    <p id="size" max-width="300" hidden>.</p>
    <p id="needs" max-width="300" hidden>.</p>
    <p id="unmet" class="warning" max-width="300" hidden>.</p>
    <p id="keys" max-width="300" hidden>.</p>
    <img id="planet" hidden/>
    <span class="columns" nowrap valign="middle">
      <p id="weight" fills>.</p>
      <span id="value" class="columns" nowrap valign="middle" hidden/>
    </span>
    <template id="coin_gold">
      <span id="coin_gold" class="joined" nowrap valign="middle">
        <img class="gold" src="icon:delapouite/token" width="16" height="16"/>
        <p id="gold_count">.</p>
      </span>
    </template>
    <template id="coin_silver">
      <span id="coin_silver" class="joined" nowrap valign="middle">
        <img class="silver" src="icon:delapouite/token" width="16" height="16"/>
        <p id="silver_count">.</p>
      </span>
    </template>
    <template id="coin_copper">
      <span id="coin_copper" class="joined" nowrap valign="middle">
        <img class="copper" src="icon:delapouite/token" width="16" height="16"/>
        <p id="copper_count">.</p>
      </span>
    </template>
    <template id="value_words"><p id="value_words"/></template>
    <span id="id_row" class="columns" nowrap valign="middle" hidden>
      <p id="item_id">.</p>
      <div id="copy_holder" width="28" height="28"/>
    </span>
  </popup>
</form>
"#
);

/// What a key's popup says it remembers (`keys::key_lines`), and the name of
/// the picture of the runes to show under it (`dom::Pictures`), if any.
pub(super) struct KeyWords {
    pub(super) lines: Vec<String>,
    pub(super) runes: Option<String>,
    /// A coating's poison, as far as it is known (`coating.rs`).
    pub(super) coating: Vec<String>,
}

/// Places the popup about `of` at `at` and writes what it says, its
/// requirements against the `viewer` (none: all met) and its size against
/// theirs (`yours`) and its set's pieces against what they wear; its id too
/// for `staff`.
pub(super) fn fill(
    dom: &mut Dom,
    of: Id,
    pointed: &Pointed,
    at: Vec2,
    (lang, viewer, yours, worn, strength): (&Lang, Option<Viewer>, Size, &[Item], u16),
    (keys, herb, staff): (KeyWords, Option<HerbWords>, bool),
) {
    let form = UiId::of(FORM, of, "box").form();
    let id = |name: &str| format!("{form}/{name}");
    dom.set(&id("box"), "left", &at.x.to_string());
    dom.set(&id("box"), "top", &at.y.to_string());
    // Its condition, when not as good as new (`bind_names` writes it).
    let perfect = condition_line(&pointed.item, 1, lang).is_none();
    dom.set_flag(&id("condition"), "hidden", perfect);
    // A herb's part ("Root"), and its effects as far as they are known.
    let (part, effects) = herb.map_or((None, None), |herb| (herb.part, Some(herb.effects)));
    let about = part.or_else(|| about(&pointed.item, lang));
    dom.set_flag(&id("about"), "hidden", about.is_none());
    dom.set_text(&id("about"), about.unwrap_or_default());
    // A weapon's damage in the viewer's hands, and its split; armour's
    // figures and cover.
    let mut damage = weapon_lines(&pointed.item, strength, lang);
    damage.extend(ranged_lines(pointed.item.top(), lang));
    damage.extend(armour_lines(pointed.item.top(), lang));
    damage.extend(keys.coating.iter().cloned());
    dom.set_flag(&id("damage"), "hidden", damage.is_empty());
    dom.set_text(
        &id("damage"),
        damage.join(
            "
",
        ),
    );
    // Locked by its owner (companions' home plan PR 2).
    let locked = (pointed.item.locked).then(|| lang.render("item-locked", &Args::new()));
    let notes: Vec<String> = (Some(pointed.notes.clone()).filter(|n| !n.is_empty()))
        .into_iter()
        .chain(locked.map(written))
        .collect();
    dom.set_flag(&id("notes"), "hidden", notes.is_empty());
    dom.set_text(&id("notes"), notes.join("\n"));
    let lines = effects.unwrap_or_else(|| bonus_lines(&pointed.item, lang));
    dom.set_flag(&id("bonuses"), "hidden", lines.is_empty());
    dom.set_text(&id("bonuses"), lines.join("\n"));
    show_set(dom, &form, set_lines(&pointed.item, worn, lang));
    let size = size_line(&pointed.item, yours, lang);
    dom.set_flag(&id("size"), "hidden", size.is_none());
    dom.set_text(&id("size"), size.unwrap_or_default());
    let (met, unmet) = need_lines(&pointed.item, viewer, lang);
    for (name, lines) in [("needs", met), ("unmet", unmet)] {
        dom.set_flag(&id(name), "hidden", lines.is_empty());
        dom.set_text(&id(name), lines.join("\n"));
    }
    dom.set_flag(&id("keys"), "hidden", keys.lines.is_empty());
    dom.set_text(&id("keys"), keys.lines.join("\n"));
    if let Some(runes) = &keys.runes {
        dom.set(&id("planet"), "src", &format!("picture:{runes}"));
    }
    dom.set_flag(&id("planet"), "hidden", keys.runes.is_none());
    let weight = weight_words(pointed.item.total_weight(), None);
    dom.set_text(&id("weight"), weight);
    show_value(dom, &form, value_pieces(&pointed.item, lang));
    dom.set_flag(&id("id_row"), "hidden", !staff);
    dom.set_text(&id("item_id"), of.to_string());
}

/// Writes each new popup's name, by its top (a herb's as known: `herb.rs`), in
/// its quality's colour, as Give Item's lists do; and its condition in the
/// colour of how well it works (`condition.rs`).
pub(super) fn bind_names(
    new: Query<(Entity, &UiId), Added<UiId>>,
    popups: Res<ItemPopups>,
    wording: Res<Wording>,
    mut commands: Commands,
) {
    for (entity, id) in &new {
        let open = popups.open.iter().find(|open| Some(open.of) == id.which());
        let Some(open) = open else {
            continue;
        };
        if id.parts() == (FORM, "condition") {
            if let Some((words, colour)) = condition_line(&open.item, open.kept, &wording.0) {
                let words = (Text::new(words), TextSize::Medium.font());
                commands
                    .entity(entity)
                    .with_child((words, TextColor(colour)));
            }
            continue;
        }
        if id.parts() != (FORM, "name") {
            continue;
        }
        let top = open.item.top();
        let colour = top.quality.map_or(NO_QUALITY_NAME, quality_colour);
        let name = open.name.clone().unwrap_or_else(|| top.name().to_owned());
        let words = (Text::new(name), TextSize::Medium.font());
        commands
            .entity(entity)
            .with_child((words, TextColor(colour)));
    }
}
