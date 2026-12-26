//! Which rows a list of skills has, parents before their children: the
//! Skills tab's, one per known skill under its nearest known skill above it,
//! and Learn Skills', every skill of the tree under its parent.

use shared::skill::{SkillId, Skills};

/// A row of a list of skills.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SkillRow {
    pub id: SkillId,
    /// The skill it is listed under, if any.
    pub under: Option<SkillId>,
    /// How many rows it is inside.
    pub depth: usize,
    /// Whether any row is listed under it, so it opens.
    pub branch: bool,
}

/// The rows for the skills known but the hidden ones, in the tree's order (practice flows up, so
/// each is under its parent once that is known).
pub fn known_rows(skills: &Skills) -> Vec<SkillRow> {
    let known: Vec<SkillId> = skills.known_shown().collect();
    let mut rows: Vec<SkillRow> = Vec::with_capacity(known.len());
    for &id in &known {
        let under = id.upwards().skip(1).find(|up| skills.knows(*up));
        let depth = under
            .and_then(|up| rows.iter().find(|row| row.id == up))
            .map_or(0, |row| row.depth + 1);
        rows.push(SkillRow {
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

/// A row for every skill of the tree but the hidden ones, in its order.
pub fn all_rows() -> Vec<SkillRow> {
    SkillId::shown()
        .map(|id| SkillRow {
            id,
            under: id.parent(),
            depth: usize::from(id.depth().saturating_sub(1)),
            branch: !id.children().is_empty(),
        })
        .collect()
}

#[cfg(test)]
mod tests;
