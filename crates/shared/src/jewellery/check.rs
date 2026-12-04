//! Checking a jewellery process (`JewelWork::check`): the rows, heat, the
//! Lap, what each row takes, the tools each part needs and allows, gems and
//! a potion. Amounts of metal and whether the design can be kept to are
//! `make::uses`'.

use super::work::Lane;
use super::{
    Heat, JewelJob, JewelRefused, JewelStep, JewelWork, Parts, Row, Tool, cutting, is_cut, rough_of,
};
use super::{abrasive_grams, lanes};
use crate::craft::Quench;
use crate::item::{Item, ItemKind};
use crate::item_form::Cut;
use crate::stock::Stock;

/// The tools finishing may use, after the join or after a row's own.
pub const FINISHING_TOOLS: [Tool; 4] =
    [Tool::Pliers, Tool::Blowpipe, Tool::Graver, Tool::Burnisher];
/// The tools that may join a necklace's rows: a soldered bail or a jump
/// ring.
pub const JOINING_TOOLS: [Tool; 2] = [Tool::Blowpipe, Tool::Pliers];

impl JewelWork<'_> {
    /// Checks it, giving what it does.
    pub fn check(&self) -> Result<JewelJob, JewelRefused> {
        if self.steps.is_empty() {
            return Err(JewelRefused::NoSteps);
        }
        check_place(self.steps, self.heat, self.lapidary)?;
        match self.top {
            Some(top) if rough_of(top).is_some() => self.check_cut(top),
            Some(top) if matches!(top.kind, ItemKind::Ring | ItemKind::Necklace) => {
                self.check_reset(top)
            }
            _ => self.check_make(),
        }
    }

    /// The tools of every step and of the blanks' work before.
    pub fn used(&self) -> Vec<Tool> {
        let mut used: Vec<Tool> = self.steps.iter().map(|step| step.tool).collect();
        for piece in [self.top, self.bottom].into_iter().flatten() {
            let before = piece.work().map(|work| work.history.roots.iter());
            let tools = before.into_iter().flatten().filter_map(|&(kind, _)| {
                Tool::ALL.into_iter().find(|tool| tool.item() == Some(kind))
            });
            used.extend(tools);
        }
        used
    }

    fn check_cut(&self, rough: &Item) -> Result<JewelJob, JewelRefused> {
        let tools: Vec<Tool> = self.steps.iter().map(|step| step.tool).collect();
        let rows_ok = self.steps.iter().all(|step| step.row == Row::Top);
        if !rows_ok || self.bottom.is_some() {
            return Err(JewelRefused::Rows);
        }
        if tools.first() != Some(&Tool::Lap) {
            return Err(JewelRefused::MissingTool(Tool::Lap));
        }
        if let Some(&other) = tools[1..].iter().find(|&&tool| tool != Tool::Burnisher) {
            return Err(JewelRefused::NotHere(other));
        }
        if !self.gems.is_empty() {
            return Err(JewelRefused::TooManyGems);
        }
        if self.potion.is_some() {
            return Err(JewelRefused::Potion);
        }
        let cut = self.cut.filter(|&cut| cut != Cut::Uncut);
        let cut = cut.ok_or(JewelRefused::NoCut)?;
        let (stone, size) = rough_of(rough).ok_or(JewelRefused::Top)?;
        let form = (self.abrasive.and_then(Item::stock))
            .filter(|form| form.stock == Stock::Abrasive)
            .ok_or(JewelRefused::Abrasive)?;
        let cutting = cutting(form.material, stone).ok_or(JewelRefused::TooHard)?;
        let grams = abrasive_grams(form.material, size);
        if form.grams < grams {
            return Err(JewelRefused::Abrasive);
        }
        Ok(JewelJob::Cut {
            stone,
            size,
            cut,
            cutting,
            abrasive: form.material,
            grams,
        })
    }

    fn check_reset(&self, piece: &Item) -> Result<JewelJob, JewelRefused> {
        let only_burnisher = self.steps.len() == 1
            && self.steps[0].tool == Tool::Burnisher
            && self.steps[0].row == Row::Top;
        if !only_burnisher {
            let other = self.steps.iter().find(|step| step.tool != Tool::Burnisher);
            return Err(other.map_or(JewelRefused::Rows, |step| JewelRefused::NotHere(step.tool)));
        }
        if self.bottom.is_some() {
            return Err(JewelRefused::Bottom);
        }
        if self.potion.is_some() {
            return Err(JewelRefused::Potion);
        }
        check_gems(self.gems)?;
        let mut emptied = piece.clone();
        super::unset(&mut emptied);
        let settings = super::settings_of(&emptied).unwrap_or(&[]);
        super::places_for(settings, self.gems).map_err(|_| JewelRefused::TooManyGems)?;
        Ok(JewelJob::Reset)
    }

    fn check_make(&self) -> Result<JewelJob, JewelRefused> {
        let draft = self.draft.ok_or(JewelRefused::NeedsDesign)?;
        let parts = Parts::of(draft).ok_or(JewelRefused::NotMade)?;
        if !draft.fits() {
            return Err(JewelRefused::DraftUnfit);
        }
        let rows = super::rows::split(self.steps)?;
        let last = self.steps.last().map(|step| step.tool);
        let finishing = last == Some(Tool::Burnisher);
        let burnishers = self.steps.iter().filter(|s| s.tool == Tool::Burnisher);
        if burnishers.count() > usize::from(finishing) {
            return Err(JewelRefused::NotHere(Tool::Burnisher));
        }
        let (top, bottom, metal) = lanes::check(self, &parts, &rows, finishing)?;
        check_finishing(&parts, &rows, finishing, bottom)?;
        if !self.gems.is_empty() {
            if !finishing || !self.used().contains(&Tool::Blowpipe) {
                return Err(JewelRefused::TooManyGems);
            }
            check_gems(self.gems)?;
        }
        if let Some(potion) = &self.potion
            && (!finishing || !matches!(potion, Quench::Potion(_)))
        {
            return Err(JewelRefused::Potion);
        }
        Ok(JewelJob::Make {
            parts,
            top,
            bottom,
            metal,
            finishing,
        })
    }
}

/// Heat for each step that needs it, and the Lap only at a Lapidary Wheel.
fn check_place(steps: &[JewelStep], heat: Heat, lapidary: bool) -> Result<(), JewelRefused> {
    for step in steps {
        if step.tool == Tool::Lap && !lapidary {
            return Err(JewelRefused::NeedsLapidary);
        }
        if !heat.serves(step.tool) {
            return Err(JewelRefused::NoHeat(step.tool));
        }
    }
    Ok(())
}

/// Every gem a cut stone.
fn check_gems(gems: &[&Item]) -> Result<(), JewelRefused> {
    match gems.iter().position(|gem| !is_cut(gem)) {
        Some(at) => Err(JewelRefused::NotCut(at)),
        None => Ok(()),
    }
}

/// A join when, and only when, an ornament is finished onto a strand; only
/// finishing's tools after it.
fn check_finishing(
    parts: &Parts,
    rows: &super::rows::Rows,
    finishing: bool,
    bottom: Lane,
) -> Result<(), JewelRefused> {
    let join = rows.after.first().copied();
    let needs_join = finishing && parts.extra.is_some();
    if needs_join && bottom == Lane::Empty {
        return Err(JewelRefused::MissingPart);
    }
    match (needs_join, join) {
        (true, None) => return Err(JewelRefused::MissingTool(Tool::Blowpipe)),
        (false, Some(_)) => return Err(JewelRefused::Rows),
        (true, Some(tool)) if !JOINING_TOOLS.contains(&tool) => {
            return Err(JewelRefused::NotHere(tool));
        }
        _ => {}
    }
    match rows
        .after
        .iter()
        .find(|tool| !FINISHING_TOOLS.contains(tool))
    {
        Some(&tool) => Err(JewelRefused::NotHere(tool)),
        None => Ok(()),
    }
}
