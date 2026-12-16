//! Colours of butchered parts: each kind of meat's (beef deep red, pork pink,
//! poultry pale, fish whitish) and each animal's usual coat, for items saved
//! before the coat was kept.

use shared::herb::Rgb;
use shared::livestock::Class;

/// The colour of this animal's raw meat.
pub fn meat_tint(animal: &str, class: Class) -> Rgb {
    match class {
        Class::Bird => match animal {
            "duck" | "muscovy_duck" | "goose" | "pigeon" => Rgb(160, 58, 52),
            _ => Rgb(232, 176, 160),
        },
        Class::Fish => match animal {
            "eel" => Rgb(222, 210, 200),
            _ => Rgb(240, 186, 168),
        },
        Class::Reptile => Rgb(230, 182, 170),
        Class::Insect => Rgb(236, 222, 186),
        Class::Mammal => match animal {
            "pig" | "rabbit" | "hare" => Rgb(222, 128, 122),
            "sheep" | "goat" | "boar" | "wolf" | "fox" | "wild_dog" | "jackal" | "hyena"
            | "lion" | "tiger" | "leopard" | "lynx" => Rgb(170, 48, 50),
            _ => Rgb(140, 30, 36),
        },
    }
}

/// This animal's usual coat or skin colour.
pub fn usual_coat(animal: &str) -> Rgb {
    match animal {
        "cattle" => Rgb(120, 72, 44),
        "highland_cattle" => Rgb(168, 92, 44),
        "water_buffalo" | "yak" | "bear" => Rgb(52, 44, 40),
        "sheep" | "alpaca" => Rgb(232, 224, 204),
        "llama" => Rgb(196, 168, 128),
        "goat" => Rgb(150, 120, 92),
        "pig" => Rgb(232, 180, 168),
        "horse" | "deer" | "elk" | "bison" => Rgb(110, 70, 42),
        "donkey" | "mule" | "rabbit" | "hare" => Rgb(132, 120, 108),
        "dromedary" | "bactrian_camel" | "antelope" | "lion" => Rgb(196, 156, 104),
        "reindeer" | "wolf" => Rgb(128, 120, 112),
        "boar" => Rgb(80, 64, 52),
        "fox" => Rgb(196, 96, 40),
        "lynx" | "jackal" => Rgb(176, 140, 100),
        "tiger" => Rgb(214, 120, 44),
        "leopard" | "hyena" => Rgb(200, 164, 100),
        "wild_dog" => Rgb(140, 110, 70),
        "crocodile" | "giant_lizard" => Rgb(86, 96, 60),
        "viper" | "python" => Rgb(120, 104, 64),
        "tortoise" => Rgb(110, 96, 70),
        "shark" | "fish" => Rgb(128, 138, 148),
        "eel" => Rgb(70, 70, 56),
        _ => Rgb(140, 110, 84),
    }
}

/// A colour moved `share` (0 to 1) of the way towards `other`.
pub fn mix(Rgb(r, g, b): Rgb, Rgb(r2, g2, b2): Rgb, share: f32) -> Rgb {
    let towards =
        |a: u8, b: u8| (f32::from(a) + (f32::from(b) - f32::from(a)) * share).round() as u8;
    Rgb(towards(r, r2), towards(g, g2), towards(b, b2))
}

/// A coat's second shade for its texture: lighter if it is dark, else darker.
pub fn shade_of(coat: Rgb) -> Rgb {
    let Rgb(r, g, b) = coat;
    let light = u16::from(r) + u16::from(g) + u16::from(b) > 300;
    let towards = if light {
        Rgb(0, 0, 0)
    } else {
        Rgb(255, 255, 255)
    };
    mix(coat, towards, 0.3)
}
