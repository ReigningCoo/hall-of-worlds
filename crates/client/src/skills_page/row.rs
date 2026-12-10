//! Filling a row of a list of skills, for the Skills tab and the debug menu's
//! Learn Skills alike: each list is a form with a `list` and two templates,
//! `branch` (a `details` whose body is a `kids` div) and `leaf` (nothing to
//! open), whose summary holds an `icon` canvas, a `name` and a `value`. Its
//! circle is drawn once the form puts a `SkillCircle` on the canvas.

use shared::skill::SkillId;

use super::circle::tenths;
use super::rows::SkillRow;
use crate::dom::Dom;

/// Copies a row into `form`'s list, or its parent's `kids`, ids numbered by
/// `SkillId::number`: one open at each level (`name="d<depth>"`), open if
/// `open`, its name and its value (hundredths; `None` for one not known).
pub fn fill_skill_row(dom: &mut Dom, form: &str, row: &SkillRow, value: Option<u32>, open: bool) {
    let n = usize::from(row.id.number());
    let template = match row.branch {
        true => "branch",
        false => "leaf",
    };
    let into = match row.under {
        Some(up) => format!("{form}/kids.{}", up.number()),
        None => format!("{form}/list"),
    };
    dom.copy_template(&format!("{form}/{template}"), &into, n);
    let id = format!("{form}/row.{n}");
    dom.set(&id, "name", &format!("d{}", row.depth));
    if row.branch && open {
        dom.set_flag(&id, "open", true);
    }
    dom.set_text(&format!("{form}/name.{n}"), row.id.name());
    show_skill_value(dom, form, row.id, value);
}

/// Writes a row's value: to a tenth, or a dash for a skill not known.
pub fn show_skill_value(dom: &mut Dom, form: &str, skill: SkillId, value: Option<u32>) {
    let words = value.map_or_else(|| "–".to_owned(), tenths);
    dom.set_text(&format!("{form}/value.{}", skill.number()), words);
}
