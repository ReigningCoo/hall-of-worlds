//! The item chosen, worked out the way the server works it out
//! (`durability::plan_repair`): each tool it needs and the quality of the
//! one found (none: not to hand), what it uses and whether enough is
//! carried, the time, its condition after, and why it can't be done now.

use shared::companion::CompanionSheet;
use shared::companion::work_repair::WorkBench;
use shared::durability::{
    Condition, Method, RepairMaterial, RepairPlace, RepairRefused, RepairTool, ToolNeed,
    find_repairable, material_grams, method, plan_repair, repair_seconds, repaired_to,
};
use shared::id::Id;
use shared::item::{Inventory, Quality};
use shared::skill::Skills;

/// What the details show for the item chosen.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Details {
    pub(super) item: Id,
    pub(super) name: String,
    pub(super) method: Method,
    pub(super) condition: Condition,
    /// Each tool it needs, with the quality of the one found.
    pub(super) tools: Vec<(ToolNeed, Option<Quality>)>,
    /// What it uses: the material and grams.
    pub(super) uses: Option<(RepairMaterial, u32)>,
    pub(super) seconds: u64,
    /// Its condition after.
    pub(super) to: u16,
    pub(super) refused: Option<RepairRefused>,
    /// A repair is under way or awaited.
    pub(super) waiting: bool,
    /// The hireling who would do it, if not the player.
    pub(super) worker: Option<String>,
}

/// The details of `id`, carried by the player, as hireling `name` would mend
/// it: with the tools and materials in its own pack (`sheet`), a town's Forge
/// and its own skills, as `shared::companion::work_repair` has it. (The
/// server also finds what is in the player's chest, at the inn.)
pub(super) fn worker_details(
    (name, sheet): (&str, &CompanionSheet),
    carried: &Inventory,
    town_forge: bool,
    id: Id,
) -> Option<Details> {
    let (gear, skills) = (sheet.gear.as_ref()?, sheet.skills.clone());
    let skills = skills.unwrap_or_default();
    let place = RepairPlace {
        town_forge,
        ..RepairPlace::default()
    };
    let work = WorkBench {
        gear,
        chest: &[],
        theirs: Some(carried.find_within(id)?),
        place,
        skills: &skills,
    };
    let details = details_of(&work.to_hand(), &place, (id, &skills), false)?;
    Some(Details {
        worker: Some(name.to_owned()),
        ..details
    })
}

/// The details of `id`, if it can still be found here.
pub(super) fn details_of(
    carried: &Inventory,
    place: &RepairPlace,
    (id, skills): (Id, &Skills),
    waiting: bool,
) -> Option<Details> {
    let (item, _) = find_repairable(carried, place, id)?;
    let method = method(item)?;
    let found_quality = |tool: RepairTool| match tool {
        RepairTool::Carried(id) => carried.find_within(id).map(|tool| tool.quality),
        RepairTool::Bench(kind) => place
            .bench
            .and_then(|bench| bench.tool(kind))
            .map(|t| t.quality),
        RepairTool::Town(_) => Some(Some(Quality::Common)),
    };
    let tools = (method.needs(carried, place).into_iter())
        .map(|need| {
            let quality = need.found.and_then(found_quality);
            (
                need.tool,
                quality.map(|quality| quality.unwrap_or(Quality::Common)),
            )
        })
        .collect();
    let to = repaired_to(item, method, skills);
    let back = u64::from(to.saturating_sub(item.condition.now));
    let uses = method
        .material()
        .map(|material| (material, material_grams(item, method, back)));
    Some(Details {
        item: id,
        name: item.name(),
        method,
        condition: item.condition,
        tools,
        uses,
        seconds: repair_seconds(method, back),
        to,
        refused: plan_repair(carried, place, id, skills).err(),
        waiting,
        worker: None,
    })
}
