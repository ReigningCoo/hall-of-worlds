//! What a work piece has been through (as a cooking intermediate's
//! `cooking::History`): its steps, each tool's sub-skill root (each tool
//! once, the lowest kept when two crafters used it) and the tools' quality in
//! tenths of a step, carried into the next process so the finished item's
//! quality counts every step.

use serde::{Deserialize, Serialize};

use super::quality::tool_tenths;
use crate::crafting_bench::Craft;
use crate::item::{ItemKind, Quality};

#[derive(Clone, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct WorkHistory {
    /// Every step worked so far, in all processes.
    pub steps: u32,
    /// The ∛ of each tool's sub-skill used (`tool::sub_root`), each tool
    /// once, the lowest kept.
    pub roots: Vec<(ItemKind, u32)>,
    /// Tenths of a quality step from the tools' own quality, a step at a
    /// time (`quality::tool_tenths`): a Rare tool +2, a Poor one −1.
    pub tool_tenths: i32,
    /// The ∛ of the sub-skill of a bench's own tool, which is no item (the
    /// Workbench's Lathe), by its bench, the lowest kept. Older saves have
    /// none.
    #[serde(default)]
    pub bench_roots: Vec<(Craft, u32)>,
}

impl WorkHistory {
    /// One more step with `tool`, its sub-skill's `root` and its quality.
    pub fn add_step(&mut self, tool: ItemKind, root: u32, quality: Option<Quality>) {
        self.steps += 1;
        self.tool_tenths += tool_tenths(quality);
        self.keep_root(tool, root);
    }

    /// One more step with `bench`'s own tool (the Workbench's Lathe), its
    /// sub-skill's `root`: no item, so no quality of its own (as Common).
    pub fn add_bench_step(&mut self, bench: Craft, root: u32) {
        self.steps += 1;
        self.keep_bench_root(bench, root);
    }

    /// Adds `other`'s steps (another work piece joined in), keeping the
    /// lower root of a tool in both.
    pub fn merge(&mut self, other: &WorkHistory) {
        self.steps += other.steps;
        self.tool_tenths += other.tool_tenths;
        for &(tool, root) in &other.roots {
            self.keep_root(tool, root);
        }
        for &(bench, root) in &other.bench_roots {
            self.keep_bench_root(bench, root);
        }
    }

    /// The roots alone, for `sums::skill_steps`.
    pub fn root_values(&self) -> Vec<u32> {
        let benches = self.bench_roots.iter().map(|&(_, root)| root);
        self.roots
            .iter()
            .map(|&(_, root)| root)
            .chain(benches)
            .collect()
    }

    fn keep_root(&mut self, tool: ItemKind, root: u32) {
        match self.roots.iter_mut().find(|(t, _)| *t == tool) {
            Some((_, kept)) => *kept = (*kept).min(root),
            None => self.roots.push((tool, root)),
        }
    }

    fn keep_bench_root(&mut self, bench: Craft, root: u32) {
        match self.bench_roots.iter_mut().find(|(b, _)| *b == bench) {
            Some((_, kept)) => *kept = (*kept).min(root),
            None => self.bench_roots.push((bench, root)),
        }
    }
}
