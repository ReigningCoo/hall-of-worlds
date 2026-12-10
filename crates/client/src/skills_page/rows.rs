//! Which rows the list has: one per known skill, parents before their
//! children, each under its nearest known skill above it.

use shared::skill::{SkillId, Skills};

/// A row of the list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Row {
    pub id: SkillId,
    /// The known skill it is listed under, if any (practice flows up, so this
    /// is its parent).
    pub under: Option<SkillId>,
    /// How many rows it is inside.
    pub depth: usize,
    /// Whether any known skill is listed under it, so it opens.
    pub branch: bool,
}

/// The rows for these skills, in the tree's order.
pub(super) fn rows(skills: &Skills) -> Vec<Row> {
    let known: Vec<SkillId> = skills.known().map(|(id, _)| id).collect();
    let mut rows: Vec<Row> = Vec::with_capacity(known.len());
    for &id in &known {
        let under = id.upwards().skip(1).find(|up| skills.knows(*up));
        let depth = under
            .and_then(|up| rows.iter().find(|row| row.id == up))
            .map_or(0, |row| row.depth + 1);
        rows.push(Row {
            id,
            under,
            depth,
            branch: false,
        });
    }
    let unders: Vec<SkillId> = rows.iter().filter_map(|row| row.under).collect();
    for row in &mut rows {
        row.branch = unders.contains(&row.id);
    }
    rows
}

#[cfg(test)]
mod tests;
