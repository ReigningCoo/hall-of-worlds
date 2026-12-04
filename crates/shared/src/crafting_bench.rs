//! Crafting benches (owner's design, 2026-11-20): furniture holding the tools
//! of one craft, for anyone to use or take from. Only the Alchemy bench so far.
//!
//! A bench is a `furniture::Furniture::CraftingBench` piece, 1 deep and 1 to
//! 3 long by its craft, back to a wall. Its tools are items kept by the server
//! (`BenchTools`), put on through a panel that never says which kinds a craft
//! takes. Someone within reach facing any cell of it (`bench_faced`) uses its
//! tools before carried ones, and works `BENCH_PERCENT` better (Alchemy:
//! `alchemy::Process::at_bench`). Placed in sites' rooms after furniture, from
//! hashes, so no generator version or golden test moves (`place_benches`).
//!
//! Hearths (cooking plan PR 8) are benches of the crafts Stove (1 × 1), Hearth
//! (1 × 2, the kitchen tools) and Range (1 × 3, a storage space too), of
//! stone, giving cooking a hearth's heat while lit (`hearth.rs`).
//!
//! The Workbench (woodwork plan PR 1) is a wooden bench 1 × 2 holding the
//! woodworking tools, with its own Lathe (`workbench.rs`).
//!
//! The Forge (smithing plan PR 1) is a stone bench 1 × 2 holding the full
//! anvil, slack tub and grindstone, fired as a hearth is (`forge.rs`).
//!
//! The Tannery (leatherwork plan PR 3) is a wooden bench 1 × 3 with only its
//! own Vat, where hides are tanned (`tannery.rs`, `shared::tanning`).
//!
//! The Leatherworker's Bench (leatherwork plan PR 4) is a wooden bench 1 × 2
//! holding the Round Knife, Awl, Last and Stamps (`leather_bench.rs`,
//! `shared::leatherwork`).
//!
//! Tailoring's benches (tailoring plan PR 4) are wooden: the Spinning Wheel
//! (1 × 1, Cards and a Spindle, its own wheel), the Loom (1 × 2, its own
//! broad loom) and the Tailor's Table (1 × 2, the Shears, Needle and Vat,
//! storage for cloth) (`tailoring_bench.rs`, `shared::tailoring`).
//!
//! Jewellery's benches (jewellery plan PR 1) are wooden: the Jeweller's
//! Bench (1 × 2, the jewellery tools, a small furnace fired as a hearth not
//! always lit) and the Lapidary Wheel (1 × 1, its own Lap, storage for
//! abrasives) (`jewellers_bench.rs`, `shared::jewellery`).
//!
//! The Glass Furnace (glass and pottery plan PR 2) is a stone bench 1 × 3
//! holding the glassblowing tools, with its own lehr, fired by kindling and
//! lit for the work (`glass_furnace.rs`, `shared::glassblowing`).
//!
//! Pottery's (glass and pottery plan PR 3): the Potter's Wheel, wooden
//! 1 × 1, its wheel its own (Throwing only at one), holding the carried
//! pottery tools, and the Kiln, stone 1 × 2, fired by kindling and lit for
//! the work, its firing its own (`pottery_bench.rs`, `shared::pottery`).

// Split into files (`cargo xtask lint` keeps files small).
mod craft;
mod faced;
mod forge;
mod glass_furnace;
mod hearth;
mod jewellers_bench;
mod leather_bench;
mod place;
mod pottery_bench;
mod spot;
mod starting;
mod tailoring_bench;
mod tannery;
mod tools;
mod workbench;

pub use craft::{Craft, KITCHEN_TOOLS};
pub use faced::bench_faced;
pub use forge::{FORGE_TOOLS, forge_percent, town_forge, town_forge_tools};
pub use glass_furnace::{
    GLASS_FURNACE_TOOLS, glass_furnace_percent, town_glass_furnace, town_glass_furnace_tools,
};
pub use hearth::{
    ASH_HEAT_SECONDS, always_lit, hearth_ash, hearth_faced, hearth_percent, hearth_weights,
    town_hearth, town_tools,
};
pub use jewellers_bench::{
    JEWELLERS_BENCH_TOOLS, jewellers_bench_percent, lapidary_wheel_percent, town_jewellers_bench,
    town_jewellers_bench_tools, town_lapidary_wheel,
};
pub use leather_bench::{
    LEATHER_BENCH_TOOLS, leather_bench_percent, town_leather_bench, town_leather_bench_tools,
};
pub use place::{bench_percent, crafts_on_level, place_benches};
pub use pottery_bench::{
    POTTERS_WHEEL_TOOLS, kiln_percent, potters_wheel_percent, town_kiln, town_potters_wheel,
    town_potters_wheel_tools,
};
pub use starting::{new_tool, starting_tools};
pub use tailoring_bench::{
    SPINNING_WHEEL_TOOLS, TAILOR_TABLE_TOOLS, loom_percent, spinning_wheel_percent,
    tailor_table_percent, town_tailor, town_tailor_tools,
};
pub use tannery::{tannery_percent, town_tannery};
pub use tools::{BenchTools, NotTaken, STORAGE_PLACES};
pub use workbench::{WORKBENCH_TOOLS, town_workbench, town_workbench_tools, workbench_percent};

/// How much better work at a bench comes out, in percent: the purity score ×
/// (100 + this)%, alongside each Pelican's (owner's 10%).
pub const BENCH_PERCENT: i32 = 10;

#[cfg(test)]
mod hearth_tests;
#[cfg(test)]
mod tailoring_bench_tests;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod workbench_tests;
