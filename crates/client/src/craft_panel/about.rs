//! A tool's tip with what it does (crafting panels plan PR 5): its name (or
//! the panel's words for it, "Retort (not carried)") then the craft's own
//! description from the language files (`craft.ftl`), "Retort: infuses ...".

use shared::lang::{Args, Lang};

use crate::common::written;

/// `name`, then what the message `does` (an id in `craft.ftl`) says.
pub fn tool_tip(name: &str, does: &str, lang: &Lang) -> String {
    let args = Args::new()
        .text("name", name)
        .text("does", written(lang.render(does, &Args::new())));
    written(lang.render("craft-tool-tip", &args))
}
