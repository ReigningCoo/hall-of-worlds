//! Footwear's own options as dropdowns offer them (leatherwork plan PR 4):
//! build, height, toe, heel, fastening and decoration, each one
//! `OptionValue::Footwear` (`option_value.rs`).

use shared::footwear::{Build, Decoration, Fastening, Heel, Height, Toe};
use shared::item_form::{Choices, Field, RollRequest};

/// One footwear option's value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FootwearValue {
    Build(Build),
    Height(Height),
    Toe(Toe),
    Heel(Heel),
    Fastening(Fastening),
    Decoration(Decoration),
}

/// A footwear field's dropdown's name in a form.
pub fn ui_name(field: Field) -> &'static str {
    match field {
        Field::Build => "build",
        Field::Height => "height",
        Field::Toe => "toe",
        Field::Heel => "heel",
        Field::Fastening => "fastening",
        _ => "decoration",
    }
}

/// What its dropdown says when nothing is asked for.
pub fn any(field: Field) -> &'static str {
    match field {
        Field::Build => "Any build",
        Field::Height => "Any height",
        Field::Toe => "Any toe",
        Field::Heel => "Any heel",
        Field::Fastening => "Any fastening",
        _ => "Any decoration",
    }
}

/// The values a footwear option can take, as `choices` found them.
pub fn values(field: Field, choices: &Choices) -> Vec<FootwearValue> {
    use FootwearValue as V;
    match field {
        Field::Build => choices.builds.iter().map(|&v| V::Build(v)).collect(),
        Field::Height => choices.heights.iter().map(|&v| V::Height(v)).collect(),
        Field::Toe => choices.toes.iter().map(|&v| V::Toe(v)).collect(),
        Field::Heel => choices.heels.iter().map(|&v| V::Heel(v)).collect(),
        Field::Fastening => choices
            .fastenings
            .iter()
            .map(|&v| V::Fastening(v))
            .collect(),
        _ => (choices.decorations.iter())
            .map(|&v| V::Decoration(v))
            .collect(),
    }
}

/// How a value reads in its dropdown: its name in the game's words.
pub fn words(value: FootwearValue) -> String {
    let name = match value {
        FootwearValue::Build(build) => format!("{build:?} build"),
        FootwearValue::Height(height) => format!("{height:?} height"),
        FootwearValue::Toe(toe) => format!("{toe:?} toe"),
        FootwearValue::Heel(heel) => format!("{heel:?} heel"),
        FootwearValue::Fastening(fastening) => format!("{fastening:?}"),
        FootwearValue::Decoration(decoration) => format!("{decoration:?}"),
    };
    spaced(&name)
}

/// "LongPoint toe" as "Long point toe".
fn spaced(name: &str) -> String {
    let mut out = String::new();
    for (index, letter) in name.chars().enumerate() {
        if letter.is_uppercase() && index > 0 && !out.ends_with(' ') {
            out.push(' ');
            out.extend(letter.to_lowercase());
        } else {
            out.push(letter);
        }
    }
    out
}

/// What a request asks of a footwear option.
pub fn asked(request: &RollRequest, field: Field) -> Option<FootwearValue> {
    use FootwearValue as V;
    match field {
        Field::Build => request.build.map(V::Build),
        Field::Height => request.height.map(V::Height),
        Field::Toe => request.toe.map(V::Toe),
        Field::Heel => request.heel.map(V::Heel),
        Field::Fastening => request.fastening.map(V::Fastening),
        _ => request.decoration.map(V::Decoration),
    }
}

/// `request` asking for `value`.
pub fn asking(request: RollRequest, value: FootwearValue) -> RollRequest {
    match value {
        FootwearValue::Build(build) => RollRequest {
            build: Some(build),
            ..request
        },
        FootwearValue::Height(height) => RollRequest {
            height: Some(height),
            ..request
        },
        FootwearValue::Toe(toe) => RollRequest {
            toe: Some(toe),
            ..request
        },
        FootwearValue::Heel(heel) => RollRequest {
            heel: Some(heel),
            ..request
        },
        FootwearValue::Fastening(fastening) => RollRequest {
            fastening: Some(fastening),
            ..request
        },
        FootwearValue::Decoration(decoration) => RollRequest {
            decoration: Some(decoration),
            ..request
        },
    }
}
