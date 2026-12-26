//! What each kind fights with and wears by nature (weapon damage and armour
//! plan PR 6, owner 2026-11-29: some creatures are known for attacking, others
//! for taking blows). Its natural weapons strike when nothing is in its hands,
//! taking turns; its coat is a layer under anything worn. How hard each weapon
//! strikes is `combat::Natural`'s, what each coat takes off `protection`'s.
//! People's kinds have next to nothing. First guesses, to balance by playing.

use super::CreatureKind;
use crate::combat::Natural;
use crate::hit_location::PartKind;

/// A kind's natural covering, from the thinnest.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Coat {
    /// A thick skin: orcs, giants, minotaurs, horses.
    ToughSkin,
    /// Small scales: kobolds, lizardfolk.
    FineScales,
    Feathers,
    /// A short coat of fur: wolves, goats, reindeer, rabbits.
    Fur,
    /// A long, shaggy coat: the coo, yaks.
    Shaggy,
    /// Wool: sheep, llamas, alpacas; best against blunt blows.
    Fleece,
    /// A thick hide: cattle, water buffalo, pigs, camels.
    Hide,
    /// A spider's or a scorpion's shell.
    Chitin,
    /// Heavy scales over plates of bone: crocodiles, giant lizards, dragons.
    Scales,
    /// A tortoise's shell, and thick scales on its head and legs.
    Shell,
}

/// Where on the body a coat lies.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Over {
    All,
    /// Only these places: a drider's spider half, not its person.
    Only(&'static [PartKind]),
}

/// A kind's natural armour: its coat, over how much of each place it lies on
/// (per mille) and where.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct NaturalArmour {
    pub coat: Coat,
    pub cover: u32,
    pub over: Over,
}

impl NaturalArmour {
    const fn all(coat: Coat) -> Option<Self> {
        Some(Self {
            coat,
            cover: 1000,
            over: Over::All,
        })
    }

    /// Whether it lies on this place.
    pub fn on(&self, part: PartKind) -> bool {
        match self.over {
            Over::All => true,
            Over::Only(parts) => parts.contains(&part),
        }
    }
}

/// A spider's or scorpion's lower half (a taur's beast parts).
const SPIDER: &[PartKind] = &[PartKind::Leg, PartKind::Flank, PartKind::Rump];
const SCORPION: &[PartKind] = &[
    PartKind::Leg,
    PartKind::Flank,
    PartKind::Rump,
    PartKind::Tail,
];

impl CreatureKind {
    /// What it strikes with when nothing is in its hands, taking turns in this
    /// order (never empty).
    pub const fn natural_weapons(self) -> &'static [Natural] {
        use CreatureKind::*;
        use Natural as N;
        match self {
            Beggar | Centaur | Dwarf | Elf | Giant | Goblin | Halfling | Human | Orc => &[N::Fist],
            Kobold => &[N::Fist, N::Claws],
            Lizardfolk => &[N::Claws, N::Bite],
            Minotaur => &[N::Fist, N::Horns],
            Birdfolk => &[N::Beak, N::Spurs],
            Drider => &[N::Fist, N::Bite],
            ScorpionMan => &[N::Fist, N::Sting],
            Wolf | Fox => &[N::Bite],
            // A crocodile's jaws; a monitor bites and rakes; a tortoise's beak.
            Crocodile => &[N::Bite],
            GiantLizard => &[N::Bite, N::Claws],
            Tortoise => &[N::Beak],
            // A dragon's or a drake's jaws, and both its forefeet's claws.
            Dragon | Drake => &[N::Bite, N::Claws, N::Claws],
            // A wyvern stands on its wings: its jaws, and the sting on its tail.
            Wyvern => &[N::Bite, N::Sting],
            // A viper's fangs; a python grips with its teeth, then squeezes.
            Viper => &[N::Bite],
            // An ooze's or a slime's acid touch (`durability::acid`).
            Ooze | Slime => &[N::Acid],
            // A floating eye's small toothed mouth under its eye; its gaze is
            // not a blow (`spell::gaze`).
            FloatingEye => &[N::Bite],
            Python | Wyrm => &[N::Bite, N::Coils],
            // The plains' dogs bite; a hyena's jaws crack bone.
            Hyena | Jackal | WildDog => &[N::Bite],
            // A bear swipes before it bites; the cats rake and bite.
            Bear => &[N::Claws, N::Bite],
            Leopard | Lion | Lynx | Tiger => &[N::Claws, N::Bite],
            // Mandibles; a breed's sting is the server's (`behaviour::Breed::sting`).
            GiantAnt => &[N::Bite],
            // A spider's fangs; a scorpion grips with its pincers, then stings.
            GiantSpider => &[N::Bite],
            GiantScorpion => &[N::Claws, N::Sting],
            // A beetle's jaws and its head shoving; a centipede's venom claws.
            GiantBeetle => &[N::Bite, N::Butt],
            GiantCentipede => &[N::Bite],
            Cattle | Coo | WaterBuffalo | Yak => &[N::Horns],
            Bison => &[N::Horns, N::Hooves],
            Antelope => &[N::Horns, N::Hooves],
            Elk => &[N::Antlers, N::Hooves],
            Goat | Sheep => &[N::Butt],
            Reindeer => &[N::Antlers],
            Deer => &[N::Antlers, N::Hooves],
            Horse | Donkey | Mule => &[N::Bite, N::Hooves],
            Alpaca | BactrianCamel | Dromedary | Llama => &[N::Bite],
            Pig | Boar => &[N::Tusks, N::Bite],
            Rabbit | Hare => &[N::Bite, N::Claws],
            Chicken | Guineafowl | Turkey => &[N::Beak, N::Spurs],
            // A swan beats with the bony bend of its wings, and pecks.
            MuteSwan => &[N::Beak, N::Wings, N::Wings],
            Duck | Goose | MuscovyDuck | Pigeon | Quail => &[N::Beak],
            // Hunters strike with their talons, then tear with their hooked
            // beaks; crows, ravens and vultures peck; a bat bites.
            Eagle | Hawk | Owl => &[N::Spurs, N::Beak],
            Crow | Raven | Vulture => &[N::Beak],
            Bat => &[N::Bite],
            // A fish nips; an eel and a shark bite (`swim`: only waders).
            Fish | Eel | Shark => &[N::Bite],
        }
    }

    /// Its `n`th natural blow in a row.
    pub fn natural_attack(self, n: u64) -> Natural {
        let weapons = self.natural_weapons();
        weapons[(n % weapons.len() as u64) as usize]
    }

    /// What its kicks strike with: hooves for the hoofed, spurs for fowl, else
    /// a foot.
    pub const fn kick_with(self) -> Natural {
        use CreatureKind::*;
        match self {
            Alpaca | Antelope | BactrianCamel | Bison | Boar | Cattle | Centaur | Coo | Deer
            | Donkey | Dromedary | Elk | Goat | Horse | Llama | Minotaur | Mule | Pig
            | Reindeer | Sheep | WaterBuffalo | Yak => Natural::Hooves,
            Chicken | Guineafowl | Turkey => Natural::Spurs,
            _ => Natural::Foot,
        }
    }

    /// Its natural armour, under anything it wears: none for most people.
    pub const fn natural_armour(self) -> Option<NaturalArmour> {
        use Coat::*;
        use CreatureKind::*;
        match self {
            Beggar | Dwarf | Elf | Goblin | Halfling | Human => None,
            // Jelly: nothing on it, its Toughness all it has.
            Ooze | Slime => None,
            // A tough, leathery hide over the ball.
            FloatingEye => NaturalArmour::all(ToughSkin),
            Centaur | Giant | Horse | Donkey | Minotaur | Mule | Orc => {
                NaturalArmour::all(ToughSkin)
            }
            Kobold | Lizardfolk => NaturalArmour::all(FineScales),
            Birdfolk | Chicken | Crow | Duck | Eagle | Goose | Guineafowl | Hawk | MuscovyDuck
            | MuteSwan | Owl | Pigeon | Quail | Raven | Turkey | Vulture => Some(NaturalArmour {
                coat: Feathers,
                cover: 800,
                over: Over::All,
            }),
            Antelope | Deer | Elk | Fox | Goat | Hare | Hyena | Jackal | Leopard | Lion | Lynx
            | Rabbit | Reindeer | Tiger | WildDog | Wolf | Bat => NaturalArmour::all(Fur),
            Bear | Bison | Boar | Coo | Yak => NaturalArmour::all(Shaggy),
            Alpaca | Llama | Sheep => NaturalArmour::all(Fleece),
            BactrianCamel | Cattle | Dromedary | Pig | WaterBuffalo => NaturalArmour::all(Hide),
            Drider => Some(NaturalArmour {
                coat: Chitin,
                cover: 1000,
                over: Over::Only(SPIDER),
            }),
            GiantAnt | GiantBeetle | GiantCentipede | GiantScorpion | GiantSpider => {
                NaturalArmour::all(Chitin)
            }
            Crocodile | Dragon | Drake | GiantLizard | Python | Viper | Wyrm | Wyvern => {
                NaturalArmour::all(Scales)
            }
            Tortoise => NaturalArmour::all(Shell),
            // A fish's scales; an eel's slimy skin; a shark's rough hide.
            Fish => NaturalArmour::all(FineScales),
            Eel => None,
            Shark => NaturalArmour::all(ToughSkin),
            ScorpionMan => Some(NaturalArmour {
                coat: Chitin,
                cover: 1000,
                over: Over::Only(SCORPION),
            }),
        }
    }
}
