//! Hirelings mending their own things at The Way Inn (companions' home plan
//! PR 10): kept there or waiting in their owner's room, a hireling repairs
//! what it wears and carries by the durability rules (`plan_repair`,
//! `apply_repair`) and its own skill sheet, with tools and materials from
//! its own pack or borrowed from the owner's room chest. Borrowed tools wear
//! as usual and go back; material used up is gone. The worst first, as
//! `choose_repair` picks; never the chest's own things. The server runs it
//! on the owner's playtime (its `companions/mending.rs`).

use crate::durability::{
    RepairPlace, RepairPlan, apply_repair, helps_repair, plan_repair, repairable,
};
use crate::id::Id;
use crate::item::{Inventory, Item, Placed, Rotation};
use crate::skill::Skills;

/// One repair a hireling has done: its gear after, and what became of each
/// thing borrowed from the chest (`None`: used up).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mended {
    pub plan: RepairPlan,
    pub gear: Inventory,
    pub chest: Vec<(Id, Option<Item>)>,
}

/// `gear` with every tool and material for repairs lying in the `chest`
/// laid in beside it (alone, never stacks or quest items): what the
/// hireling works with. The ids borrowed.
pub(super) fn with_borrowed(gear: &Inventory, chest: &[Item]) -> (Inventory, Vec<Id>) {
    let mut work = gear.clone();
    let mut borrowed = Vec::new();
    let usable =
        |item: &&Item| item.above.is_empty() && !item.holds_quest_item() && helps_repair(item);
    for item in chest.iter().filter(usable) {
        borrowed.push(item.id);
        // Laid in only for working out: never placed in its grid for good.
        work.items.push(Placed {
            item: item.clone(),
            x: 0,
            y: 0,
            rotation: Rotation::default(),
        });
    }
    (work, borrowed)
}

/// The next repair a hireling with `gear` and `skills` would do, with the
/// `chest`'s tools and materials to hand: of its own things that can be
/// mended now, the one working worst. `None` with nothing to do.
pub fn next_mending(gear: &Inventory, chest: &[Item], skills: &Skills) -> Option<RepairPlan> {
    let (work, _) = with_borrowed(gear, chest);
    let place = RepairPlace::default();
    (repairable(gear, &place).into_iter())
        .filter_map(|found| {
            let plan = plan_repair(&work, &place, found.item.id, skills).ok()?;
            Some((found.item.condition.effectiveness(), plan))
        })
        .min_by_key(|(effectiveness, _)| *effectiveness)
        .map(|(_, plan)| plan)
}

/// Does the next repair (`next_mending`): `None` with nothing to do.
pub fn mend(
    gear: &Inventory,
    chest: &[Item],
    skills: &Skills,
    new_id: &mut impl FnMut() -> Id,
) -> Option<Mended> {
    let plan = next_mending(gear, chest, skills)?;
    let (mut work, borrowed) = with_borrowed(gear, chest);
    apply_repair(&plan, &mut work, None, None, new_id)?;
    let mut back = Vec::with_capacity(borrowed.len());
    for id in borrowed {
        let at = work.items.iter().position(|placed| placed.item.id == id);
        back.push((id, at.map(|at| work.items.remove(at).item)));
    }
    Some(Mended {
        plan,
        gear: work,
        chest: back,
    })
}
