//! Developer tools' Inspect Mob: a mob as the server knows it, in lines of words.

use shared::creature::CreatureKind;
use shared::protocol::CharacterId;

use super::Mob;
use super::choice::Choice;
use super::think::Intention;

/// What the server knows of `mob`, as seen by a player of `kind` playing
/// `character`, at action tick `tick`.
pub(super) fn describe(
    mob: &Mob,
    kind: CreatureKind,
    character: Option<&CharacterId>,
    tick: u64,
    frozen: bool,
) -> Vec<String> {
    let mut lines = vec![
        format!("{} ({:?})", mob.kind.def().name, mob.id),
        format!(
            "At {}, {}; home {}, {} on level {}",
            mob.position.0, mob.position.1, mob.home.0, mob.home.1, mob.home_level
        ),
        format!("Doing: {:?}", mob.doing),
        format!("Alertness: {:?}", mob.wariness.stage()),
        mob.think.describe(tick),
        super::brain::describe(mob),
        format!(
            "Last turn: {}",
            mob.think.acted.map_or("nothing".into(), Intention::name)
        ),
        format!(
            "Target: {}",
            mob.target.map_or("none".into(), |id| format!("{id:?}"))
        ),
        format!("Health: {:.1}", mob.health(tick).as_f32()),
        format!("Attributes: {:?}", mob.attributes),
        format!("Feels: {:?} towards you", mob.feeling(kind, character)),
    ];
    lines.extend(super::colony::describe(mob));
    if let Some(character) = character {
        let opinion = mob.memory.opinion(character) as f64 / 1000.0;
        lines.push(format!("Opinion of you: {opinion:.1} Health"));
        if mob.memory.provoked(character) {
            lines.push("Killing it would be self-defence".into());
        }
    }
    lines.push(match mob.alignment {
        Some(alignment) => format!(
            "Alignment: {} ({})",
            alignment.value(),
            alignment.band().name()
        ),
        None => "Alignment: none".into(),
    });
    lines.extend(scores(mob, character));
    if let Some(breath) = shared::breath::breath_of(mob.kind, mob.id, 0) {
        lines.push(format!("Breath: {}", breath.name()));
    }
    lines.push(format!("Speed: {}; scent {}%", mob.speed, mob.scent));
    lines.push(format!("Wields: {:?}", mob.wielded));
    lines.push(format!("Wears: {} things", mob.shown.len()));
    let mut notes = Vec::new();
    if mob.still {
        notes.push("Still");
    }
    if mob.is_dev_made() {
        notes.push("Made by dev tools");
    }
    if frozen {
        notes.push("Frozen");
    }
    if !notes.is_empty() {
        lines.push(notes.join(", "));
    }
    lines
}

/// Its band and its choices as last scored (`choice`), the one chosen marked.
fn scores(mob: &Mob, character: Option<&CharacterId>) -> Vec<String> {
    let scores = &mob.scores;
    let mut lines = vec![format!("Band: {:?}", mob.band)];
    if scores.options.is_empty() {
        lines.push("Choices: none scored yet".into());
        return lines;
    }
    let who = |id| match character {
        Some(character) if character.0 == id => "you".to_string(),
        _ => format!("{id:?}"),
    };
    let options: Vec<String> = (scores.options.iter())
        .map(|option| {
            let chosen = match scores.chosen == Some(option.choice) {
                true => " (chosen)",
                false => "",
            };
            let about = match option.choice {
                Choice::Take(at) => format!("bag at {:?}", at.cell()),
                Choice::Cast { spell, at } => format!("spell {spell} at {}", who(at)),
                Choice::Drink(stack) => format!("potion {stack:?}"),
                _ => option.choice.who().map(who).unwrap_or_default(),
            };
            let means = Intention::of_choice(option.choice).map_or(String::new(), |intention| {
                format!(" ({})", intention.name())
            });
            let name = option.choice.name();
            format!("{name}{means} {about} {}{chosen}", option.score)
        })
        .collect();
    lines.push(format!("Choices: {}", options.join(", ")));
    lines.push(format!("Fear: {}", scores.fear));
    lines
}
