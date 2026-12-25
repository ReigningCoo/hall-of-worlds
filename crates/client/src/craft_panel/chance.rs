//! A process's chance in words, the same in every craft's panel.

use shared::craft::CERTAIN;

/// A chance in hundredths of a percent, as a percentage: "100", "12.5". Skill
/// past certain shows as certain, never over 100.
pub fn percent(chance: u32) -> String {
    let chance = chance.min(CERTAIN);
    let whole = chance / (CERTAIN / 100);
    let tenths = chance % (CERTAIN / 100) / (CERTAIN / 1000);
    match tenths {
        0 => format!("{whole}"),
        tenths => format!("{whole}.{tenths}"),
    }
}

/// "Chance 87.5%".
pub fn chance_words(chance: u32) -> String {
    format!("Chance {}%", percent(chance))
}

#[cfg(test)]
mod tests;
