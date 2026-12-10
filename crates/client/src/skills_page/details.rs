//! What a skill's popup says of it.

use shared::skill::{SkillId, Skills};

use super::circle::tenths;

/// Its path, its own value, what a check with it counts, its practice and the
/// attributes it leans on.
pub(super) fn describe(skills: &Skills, id: SkillId) -> String {
    let mut path: Vec<_> = id.upwards().map(SkillId::name).collect();
    path.reverse();
    let leans: Vec<_> = id.leans().iter().map(|which| which.name()).collect();
    format!(
        "{}: {} ({} in checks), from {} practice. Leans on {}.",
        path.join(" › "),
        tenths(skills.value(id)),
        tenths(skills.total(id)),
        skills.practice(id),
        leans.join(" and "),
    )
}

#[cfg(test)]
mod tests;
