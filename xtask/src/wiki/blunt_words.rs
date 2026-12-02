//! The words a blunt weapon's page uses for its parts, hands, blows and
//! ensnaring, and its page's file name.

use shared::blade::Hands;
use shared::blunt::{Back, Head, Join, Loudness, Snare, Top};

/// A blunt weapon's page's file name, without `.md`, and its picture's: its
/// name in lower case, plain letters for accented ones, hyphens between words
/// and no apostrophes ("Cat o' Nine Tails": `cat-o-nine-tails`).
pub(super) fn file_name(name: &str) -> String {
    let plain: String = (name.to_lowercase().chars())
        .filter(|&letter| letter != '\'')
        .map(|letter| match letter {
            'ā' | 'à' | 'á' | 'ä' => 'a',
            'ō' | 'ó' | 'ö' => 'o',
            'ī' | 'í' | 'ï' => 'i',
            'ū' | 'ü' => 'u',
            'é' | 'è' => 'e',
            'ç' => 'c',
            letter if letter.is_ascii_alphanumeric() => letter,
            _ => '-',
        })
        .collect();
    let words: Vec<&str> = plain.split('-').filter(|word| !word.is_empty()).collect();
    words.join("-")
}

/// The values seen, most often first: "Oak", or "Mostly oak; some ash".
pub(super) fn either<T: Copy>(seen: &[T], word: fn(T) -> &'static str) -> String {
    let words: Vec<String> = (seen.iter().take(4))
        .map(|&value| word(value).to_lowercase())
        .collect();
    capital(&match words.as_slice() {
        [] => "none".into(),
        [only] => only.clone(),
        [first, rest @ ..] => format!("mostly {first}; some {}", rest.join("; some ")),
    })
}

/// Parts seen, most often first, leaving out `none`: "A knob or thickened",
/// "Sometimes a beak or a spike". Empty if there is never anything.
pub(super) fn parts<T: Copy + PartialEq>(
    seen: &[T],
    none: T,
    word: fn(T) -> &'static str,
) -> String {
    let words: Vec<&str> = (seen.iter())
        .filter(|&&value| value != none)
        .map(|&value| word(value))
        .collect();
    if words.is_empty() {
        return String::new();
    }
    let sometimes = if seen.contains(&none) {
        "sometimes "
    } else {
        ""
    };
    capital(&format!("{sometimes}{}", words.join(" or ")))
}

/// The text with a capital first letter.
pub(super) fn capital(text: &str) -> String {
    let mut letters = text.chars();
    letters
        .next()
        .map(|first| first.to_uppercase().chain(letters).collect())
        .unwrap_or_default()
}

pub(super) fn hands(hands: Hands) -> &'static str {
    match hands {
        Hands::One => "one hand",
        Hands::OneOrTwo => "one hand or two",
        Hands::Two => "two hands",
    }
}

pub(super) fn head(head: Head) -> &'static str {
    match head {
        Head::Plain => "a plain end",
        Head::Thickened => "thickened",
        Head::Knob => "a knob",
        Head::Paddle => "flat, as a paddle",
        Head::Crook => "a crook",
        Head::Sap => "lead in leather",
        Head::Disc => "a disc",
        Head::Pear => "pear-shaped",
        Head::Flanged => "flanged",
        Head::SpikedBall => "a spiked ball",
        Head::Studded => "studded",
        Head::Block => "a block of wood",
        Head::Face => "a hammer's face",
        Head::Pick => "a pick",
        Head::Spade => "a spade, struck with the flat",
        Head::Weight => "a weight",
        Head::Dart => "a dart",
        Head::Stick => "another stick",
        Head::Lash => "a lash",
        Head::Rods => "iron rods joined by rings",
        Head::Bar => "a bar across the knuckles",
        Head::Wraps => "thongs wound round the hand",
        Head::SideHandle => "a handle out from the side",
        Head::Hook => "a hook to catch a blade",
        Head::Prongs => "three prongs",
        Head::Fan => "an iron fan",
    }
}

pub(super) fn top(top: Top) -> &'static str {
    match top {
        Top::None => "nothing",
        Top::ShortSpike => "a short spike",
        Top::LongSpike => "a long spike",
    }
}

pub(super) fn back(back: Back) -> &'static str {
    match back {
        Back::None => "nothing",
        Back::Beak => "a beak",
        Back::Spike => "a spike",
        Back::Peen => "a small hammer's face",
        Back::Claw => "a claw",
        Back::Wedge => "a wedge",
        Back::Pick => "a second point",
        Back::Adze => "an adze's flat blade, too blunt to cut",
    }
}

pub(super) fn join(join: Join) -> &'static str {
    match join {
        Join::None => "nothing",
        Join::Chain => "a chain",
        Join::Rope => "a rope",
        Join::Thong => "a leather thong",
        Join::Rings => "iron rings",
    }
}

pub(super) fn loudness(loudness: Loudness) -> &'static str {
    match loudness {
        Loudness::Silent => "near silent",
        Loudness::Quiet => "quiet",
        Loudness::Ordinary => "as loud as most",
        Loudness::Loud => "loud: a whip's crack",
    }
}

pub(super) fn snare(snare: Snare) -> &'static str {
    match snare {
        Snare::Winds => "Winds round whoever it strikes, every blow",
        Snare::Wraps => {
            "Wraps round whoever it strikes now and then, more often the more skill you have"
        }
    }
}

/// What a blow is, in whole per cents, the most first: "Blunt 80%, Stab 20%", as an item's popup.
pub(super) fn shares((cut, stab, blunt): (u32, u32, u32)) -> String {
    let mut parts = [("Blunt", blunt), ("Stab", stab), ("Cut", cut)];
    parts.sort_by_key(|(_, share)| std::cmp::Reverse(*share));
    let parts: Vec<String> = (parts.iter())
        .filter(|(_, share)| *share > 0)
        .map(|(word, share)| format!("{word} {share}%"))
        .collect();
    parts.join(", ")
}
