//! The animals drawn so far, each with its body's measurements, parts and sexes.

use super::super::measured::COW;
use super::super::measured_heads::{COW_HEAD, HORSE_HEAD, WOLF_HEAD};
use super::super::parts::{Ears, Feet, Horns, NONE, Parts, Snout, Tail, Toes, Wings};
use super::arachnids::{GIANT_SCORPION, GIANT_SPIDER};
use super::dragon_forms::DRAGON;
use super::dragons::{DRAKE, WYVERN};
use super::fishes::{EEL, FISH, SHARK};
use super::insects::{GIANT_ANT, GIANT_BEETLE, GIANT_CENTIPEDE};
use super::livestock::{GOAT, PIG, SHEEP, WATER_BUFFALO, YAK};
use super::livestock_birds::{DUCK, GOOSE, GUINEAFOWL, MUSCOVY_DUCK, PIGEON, QUAIL, TURKEY};
use super::livestock_more::{
    ALPACA, BACTRIAN_CAMEL, DONKEY, DROMEDARY, LLAMA, MULE, RABBIT, REINDEER,
};
use super::masses::{OOZE, SLIME};
use super::orb::FLOATING_EYE;
use super::plains::{ANTELOPE, BISON, ELK, HYENA, JACKAL, WILD_DOG};
use super::predators::{BEAR, LEOPARD, LION, LYNX, TIGER};
use super::reptiles::{CROCODILE, GIANT_LIZARD, TORTOISE};
use super::serpents::{PYTHON, VIPER};
use super::wild_birds::{BAT, CROW, EAGLE, HAWK, MUTE_SWAN, OWL, RAVEN, VULTURE};
use super::woodland::{BOAR, DEER, FOX, HARE};
use super::wyrm::WYRM;
use super::{Beast, Bird, CHICKEN_HEAD, Fourfoot, Plan, bird_sexes, livestock_sexes, sexes};
use super::{kept_trunks, wild_trunks};

/// The animals drawn, measured from the research's heights and lengths (the
/// middle of each range); the kept animals after the first five are in
/// `livestock.rs`, `livestock_more.rs` and `livestock_birds.rs`.
pub static BEASTS: [Beast; 68] = [
    Beast {
        name: "Horse",
        plan: Plan::Fourfoot(Fourfoot {
            withers: 1580,
            body: 1100,
            barrel: (270, 340),
            fore: [100, 79, 50, 45],
            hind: [145, 125, 70, 50],
            foot: 100,
            neck: (650, 39, 150),
            head: (860, 45, &HORSE_HEAD),
            coat: 0,
            measured: &kept_trunks::HORSE,
        }),
        parts: Parts {
            snout: Snout::Muzzle,
            snout_length: 420,
            ears: 120,
            ear_shape: Ears::Upright,
            tail: 900,
            feet: Feet::Hooves,
            toes: Toes::One,
            mane: 140,
            tail_hair: 700,
            ..NONE
        },
        sexes: None,
    },
    Beast {
        name: "Wolf",
        plan: Plan::Fourfoot(Fourfoot {
            withers: 740,
            body: 720,
            barrel: (110, 160),
            fore: [68, 56, 42, 38],
            hind: [76, 58, 41, 38],
            foot: 110,
            neck: (295, 45, 112),
            head: (290, 8, &WOLF_HEAD),
            coat: 25,
            measured: &wild_trunks::WOLF,
        }),
        parts: Parts {
            snout: Snout::Long,
            snout_length: 170,
            ears: 90,
            ear_shape: Ears::Upright,
            tail: 450,
            tail_shape: Tail::Bushy,
            feet: Feet::Digitigrade,
            ..NONE
        },
        sexes: None,
    },
    Beast {
        name: "Cattle",
        plan: Plan::Fourfoot(Fourfoot {
            withers: 1350,
            body: 1250,
            barrel: (320, 380),
            fore: [105, 78, 46, 42],
            hind: [130, 103, 58, 51],
            foot: 104,
            neck: (420, 75, 180),
            head: (560, 40, &COW_HEAD),
            coat: 0,
            measured: &COW,
        }),
        parts: Parts {
            snout: Snout::Muzzle,
            snout_length: 330,
            ears: 130,
            ear_shape: Ears::Sideways,
            horns: Horns::Bull,
            horn_length: 350,
            tail: 800,
            tail_shape: Tail::Thin,
            feet: Feet::Hooves,
            tail_hair: 220,
            dewlap: 130,
            udder: 160,
            ..NONE
        },
        sexes: Some(livestock_sexes::CATTLE),
    },
    Beast {
        name: "Coo",
        // Highland cattle: lower than other cattle, with a thick double coat, long
        // horns, a fringe over the eyes and a full switch.
        plan: Plan::Fourfoot(Fourfoot {
            withers: 1150,
            body: 1150,
            barrel: (300, 350),
            fore: [100, 76, 46, 42],
            hind: [124, 98, 56, 50],
            foot: 100,
            neck: (360, 75, 170),
            head: (510, 40, &COW_HEAD),
            coat: 70,
            measured: &COW,
        }),
        parts: Parts {
            snout: Snout::Muzzle,
            snout_length: 290,
            ears: 130,
            ear_shape: Ears::Sideways,
            horns: Horns::Upturned,
            horn_length: 500,
            tail: 750,
            tail_shape: Tail::Thin,
            feet: Feet::Hooves,
            tail_hair: 330,
            dewlap: 110,
            udder: 140,
            fringe: 150,
            ..NONE
        },
        sexes: Some(sexes::COO),
    },
    Beast {
        name: "Chicken",
        plan: Plan::Bird(Bird {
            hips: 170,
            body: (240, 65),
            barrel: (75, 90),
            leg: 14,
            neck: (70, 20, 28),
            head: (80, 0, &CHICKEN_HEAD),
        }),
        parts: Parts {
            snout: Snout::Beak,
            snout_length: 30,
            comb: 28,
            wattles: 28,
            tail: 100,
            tail_shape: Tail::Fan,
            feet: Feet::Talons,
            wings: Wings::Folded,
            ..NONE
        },
        sexes: Some(bird_sexes::CHICKEN),
    },
    SHEEP,
    GOAT,
    PIG,
    WATER_BUFFALO,
    YAK,
    DONKEY,
    MULE,
    DROMEDARY,
    BACTRIAN_CAMEL,
    LLAMA,
    ALPACA,
    REINDEER,
    RABBIT,
    DUCK,
    MUSCOVY_DUCK,
    GOOSE,
    TURKEY,
    GUINEAFOWL,
    PIGEON,
    QUAIL,
    GIANT_ANT,
    GIANT_SPIDER,
    GIANT_SCORPION,
    GIANT_BEETLE,
    GIANT_CENTIPEDE,
    DEER,
    BOAR,
    FOX,
    HARE,
    BEAR,
    LYNX,
    LION,
    TIGER,
    LEOPARD,
    ANTELOPE,
    BISON,
    ELK,
    WILD_DOG,
    JACKAL,
    HYENA,
    CROCODILE,
    GIANT_LIZARD,
    TORTOISE,
    VIPER,
    PYTHON,
    OOZE,
    SLIME,
    FLOATING_EYE,
    CROW,
    RAVEN,
    HAWK,
    EAGLE,
    OWL,
    VULTURE,
    MUTE_SWAN,
    BAT,
    FISH,
    EEL,
    SHARK,
    DRAGON,
    DRAKE,
    WYVERN,
    WYRM,
];
