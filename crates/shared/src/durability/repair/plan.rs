//! One repair worked out (`plan_repair`), as both sides judge it: what it
//! needs, how much comes back by the matching sub-skill, what it uses and
//! how long it takes. The server checks it again when it lands.

use super::every::every_item;
use super::tools::material_piece;
use super::{Method, RepairTool, method};
use crate::crafting_bench::BenchTools;
use crate::herb::{skill_percent, skill_value};
use crate::id::Id;
use crate::item::{Inventory, Item};
use crate::skill::Skills;

use super::super::FULL;

/// A repair's time at the least, in seconds, and what restoring the whole
/// 100% adds (Claude's first guesses).
pub const REPAIR_SECONDS: u64 = 5;
pub const REPAIR_SECONDS_FULL: u64 = 25;
/// Cleaning a crafting tool: a short time, whatever its wear (owner).
pub const CLEAN_SECONDS: u64 = 4;
/// Of what is restored, what a repair uses of its material, in percent of
/// the item's own weight at 100% restored: rings for mail, thread, a little
/// wood (Claude's first guesses).
const MATERIAL_PERCENT: [(Method, u64); 3] =
    [(Method::Mail, 10), (Method::Stitch, 2), (Method::Carve, 5)];

/// Where the item to repair is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RepairAt {
    /// Carried, worn or held.
    Carried,
    /// A tool on the crafting bench faced.
    Bench,
}

/// One repair as it would go now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RepairPlan {
    pub item: Id,
    pub at: RepairAt,
    pub method: Method,
    /// Its condition after the repair, in hundredths of a percent: never
    /// above its ceiling.
    pub now: u16,
    /// The tools it uses, each worn a step's use.
    pub tools: Vec<RepairTool>,
    /// The carried piece of material it uses, and how many grams.
    pub material: Option<(Id, u32)>,
    /// How long it takes, in seconds.
    pub seconds: u64,
}

/// Why a repair can't be done now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RepairRefused {
    /// No such item carried or on the bench faced.
    NotHere,
    /// It is already at its ceiling: decay is never undone.
    NothingToRepair,
    /// Nothing mends it (it doesn't wear, or glass and stone).
    CantRepair,
    /// A tool it needs isn't to hand.
    NoTool,
    /// Not enough of its material is carried.
    NoMaterial,
}

/// How much a repair of `item` by `method` brings back: cleaning all the
/// way to the ceiling; otherwise half what is missing at no sub-skill, all
/// of it at 100% (owner: by the matching sub-skill, up to the ceiling), at
/// least a hundredth. Its condition after.
pub fn repaired_to(item: &Item, method: Method, skills: &Skills) -> u16 {
    let (now, ceiling) = (item.condition.now, item.condition.ceiling);
    let missing = u64::from(ceiling.saturating_sub(now));
    let Some(path) = method.sub_skill() else {
        return ceiling;
    };
    let skill = u64::from(skill_percent(skill_value(skills, path)).min(100));
    let back = (missing * (50 + skill / 2) / 100).max(1).min(missing);
    now + back as u16
}

/// Works out repairing (or cleaning) the item `id`, carried or on `bench`
/// (the crafting bench faced, if any), by what is carried and `skills`.
pub fn plan_repair(
    carried: &Inventory,
    bench: Option<&BenchTools>,
    id: Id,
    skills: &Skills,
) -> Result<RepairPlan, RepairRefused> {
    let (item, at) = match every_item(carried).into_iter().find(|item| item.id == id) {
        Some(item) => (item, RepairAt::Carried),
        None => {
            let tools = bench.map(BenchTools::tools).unwrap_or_default();
            let item = tools.iter().find(|tool| tool.id == id);
            (item.ok_or(RepairRefused::NotHere)?, RepairAt::Bench)
        }
    };
    let method = method(item).ok_or(RepairRefused::CantRepair)?;
    if item.condition.now >= item.condition.ceiling {
        return Err(RepairRefused::NothingToRepair);
    }
    let tools = method.tools(carried, bench).ok_or(RepairRefused::NoTool)?;
    let now = repaired_to(item, method, skills);
    let back = u64::from(now - item.condition.now);
    let material = match method.material() {
        None => None,
        Some(material) => {
            let grams = material_grams(item, method, back);
            let (piece, have) =
                material_piece(carried, material).ok_or(RepairRefused::NoMaterial)?;
            if have < grams {
                return Err(RepairRefused::NoMaterial);
            }
            Some((piece, grams))
        }
    };
    let seconds = match method {
        Method::Clean => CLEAN_SECONDS,
        _ => REPAIR_SECONDS + REPAIR_SECONDS_FULL * back / u64::from(FULL),
    };
    Ok(RepairPlan {
        item: id,
        at,
        method,
        now,
        tools,
        material,
        seconds,
    })
}

/// The grams of its material a repair bringing `back` hundredths uses: a
/// share of the item's own weight, at least a gram.
pub fn material_grams(item: &Item, method: Method, back: u64) -> u32 {
    let percent = (MATERIAL_PERCENT.iter())
        .find(|(of, _)| *of == method)
        .map_or(0, |(_, percent)| *percent);
    let grams = u64::from(item.own_weight()) * back * percent / (u64::from(FULL) * 100);
    grams.max(1) as u32
}

/// The item a repair asked for without choosing would mend: of those that
/// can be repaired or cleaned now, carried or on `bench`, the one working
/// worst (least effective), the first found on a tie.
pub fn choose_repair(
    carried: &Inventory,
    bench: Option<&BenchTools>,
    skills: &Skills,
) -> Option<Id> {
    let on_bench = bench.map(BenchTools::tools).unwrap_or_default();
    (every_item(carried).into_iter().chain(on_bench))
        .filter(|item| plan_repair(carried, bench, item.id, skills).is_ok())
        .min_by_key(|item| item.condition.effectiveness())
        .map(|item| item.id)
}

/// Whether anything carried can be repaired or cleaned now with what is
/// carried: what teaches the Repair ability.
pub fn can_repair_carried(carried: &Inventory) -> bool {
    let skills = Skills::default();
    (every_item(carried).into_iter())
        .any(|item| plan_repair(carried, None, item.id, &skills).is_ok())
}
