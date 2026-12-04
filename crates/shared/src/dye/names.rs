//! Colours' names: the nearest of a list of dyers' and heralds' names
//! (Claude's first guesses for the owner to tune).

use crate::herb::Rgb;

/// Every colour name and where it sits.
pub const COLOUR_NAMES: [(&str, Rgb); 24] = [
    ("White", Rgb(236, 232, 222)),
    ("Grey", Rgb(128, 126, 122)),
    ("Black", Rgb(32, 30, 32)),
    ("Brown", Rgb(102, 66, 38)),
    ("Russet", Rgb(128, 70, 27)),
    ("Tawny", Rgb(170, 110, 50)),
    ("Ochre", Rgb(200, 142, 52)),
    ("Saffron", Rgb(244, 196, 48)),
    ("Yellow", Rgb(228, 208, 70)),
    ("Orange", Rgb(222, 120, 40)),
    ("Scarlet", Rgb(204, 40, 30)),
    ("Crimson", Rgb(165, 20, 45)),
    ("Madder", Rgb(172, 52, 42)),
    ("Rose", Rgb(212, 116, 136)),
    ("Murrey", Rgb(128, 30, 72)),
    ("Purple", Rgb(102, 36, 110)),
    ("Violet", Rgb(140, 84, 170)),
    ("Indigo", Rgb(46, 42, 110)),
    ("Blue", Rgb(44, 76, 152)),
    ("Sky Blue", Rgb(122, 162, 212)),
    ("Verdigris", Rgb(72, 150, 132)),
    ("Green", Rgb(52, 112, 52)),
    ("Olive", Rgb(112, 110, 42)),
    ("Sage", Rgb(140, 156, 116)),
];

/// The name of the colour nearest `colour` (by the squared distance between
/// them, the first on a tie).
pub fn colour_name(colour: Rgb) -> &'static str {
    let distance = |to: Rgb| {
        let gap = |a: u8, b: u8| (i32::from(a) - i32::from(b)).pow(2);
        gap(colour.0, to.0) + gap(colour.1, to.1) + gap(colour.2, to.2)
    };
    let nearest = COLOUR_NAMES.iter().min_by_key(|(_, at)| distance(*at));
    nearest.map_or("Natural", |(name, _)| name)
}
