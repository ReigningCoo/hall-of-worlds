//! Woodwork (woodwork plan, owner 2026-12-01): one row of steps, as
//! Alchemy's, each with one of seven tools, each tool with its own sub-skill
//! under Woodwork. PR 1 has the tools and their sub-skills; the rules come in
//! PR 2. The Workbench (`crafting_bench::Craft::Workbench`) holds the tools
//! and has the Lathe.

// Split into files (`cargo xtask lint` keeps files small).
mod tool;

pub use tool::{
    CARVING, HEWING, JOINERY, MALLET, RIVING, SAWING, SHAVING, TURNING, Tool, WOODWORK, is_mallet,
};

#[cfg(test)]
mod tests;
