//! The panel's words: what is wrong with a design, what it costs part by
//! part, and when a where not yet unlocked unlocks.

use shared::skill::{SkillId, Skills, VALUE_SCALE};
use shared::spell::{DesignError, Spell, Where, cost_factors};
use shared::vitals::PER_POINT;

use super::piece::where_name;

/// What is wrong, in words.
pub(super) fn problem_words(error: DesignError) -> String {
    match error {
        DesignError::Empty => "Add a where or an effect to begin.".to_owned(),
        DesignError::TooManySteps => {
            format!("A spell has at most {} steps.", shared::spell::MAX_STEPS)
        }
        DesignError::NoEffect => "Add an effect: without one it does nothing.".to_owned(),
        DesignError::WhereAtEnd => "The last step is a where: add an effect after it.".to_owned(),
        DesignError::EmptyStep => "A step holds no effects.".to_owned(),
        DesignError::TooManyEffects => format!(
            "A step holds at most {} effects.",
            shared::spell::MAX_EFFECTS
        ),
        DesignError::ZeroCount => "A where or an effect is stacked no times.".to_owned(),
        DesignError::TooManyWheres => format!(
            "A step merges at most {} wheres.",
            shared::spell::MAX_WHERES
        ),
        DesignError::FilterNotFirst => "Filters work only in the first step.".to_owned(),
        DesignError::Locked(place) => format!("{} isn't unlocked yet.", where_name(place)),
        DesignError::SelfMisses(place) => self_misses_words(place),
    }
}

/// Why Self can't go on this where first.
pub(super) fn self_misses_words(place: Where) -> String {
    format!(
        "Self can't go on {}: it never hits its own caster. Use it on Surround or Point, \
         or start with an effect.",
        where_name(place)
    )
}

/// Thousandths of a point as a number of points: whole, or to one place.
fn points(thousandths: u64) -> String {
    let tenths = thousandths.div_ceil(PER_POINT as u64 / 10);
    match tenths % 10 {
        0 => format!("{}", tenths / 10),
        rest => format!("{}.{rest}", tenths / 10),
    }
}

/// What it costs: "Costs 10 Mana (2 × 5)", what is multiplied together
/// (`spell::cost_factors`: effect steps in a row as one) when there is more
/// than one.
pub(super) fn cost_words(spell: &Spell, skills: &Skills, total: u32) -> String {
    let factors: Vec<String> = (cost_factors(spell, Some(skills)).into_iter())
        .map(points)
        .collect();
    match factors.len() {
        0 => String::new(),
        1 => format!("Costs {total} Mana."),
        _ => format!("Costs {total} Mana ({}).", factors.join(" × ")),
    }
}

/// Hundredths of a percent as a percentage, to two places.
fn percent(hundredths: u64) -> String {
    let scale = u64::from(VALUE_SCALE);
    format!("{}.{:02}%", hundredths / scale, hundredths % scale)
}

/// When a where unlocks, for its tip while it is locked: at Magic
/// ⌈n³ ÷ 6⌉%, n being its place counting from 1
/// (`shared::spell::unlocked_wheres`), with the Magic now.
pub(super) fn unlock_words(place: Where, skills: &Skills) -> String {
    let n = place as u64 + 1;
    let needed = (n * n * n * u64::from(VALUE_SCALE)).div_ceil(6);
    let magic = SkillId::find("magic").map_or(0, |id| u64::from(skills.value(id)));
    format!(
        "(Unlocks at Magic {}; now {}.)",
        percent(needed),
        percent(magic)
    )
}
