//! How well a kind of creature senses others, from the
//! creature research (`docs/context/research-creatures.md`).

use super::CreatureKind;

/// How good one sense is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Acuity {
    None,
    Poor,
    Normal,
    Keen,
}

/// How well a kind sees without light: not used until light is a shared rule.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum DarkSight {
    /// Needs light.
    None,
    /// Gets by in dim light.
    Low,
    /// Sees in the dark.
    Dark,
}

/// How well a kind senses what is round it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Senses {
    pub sight: Acuity,
    pub dark: DarkSight,
    pub hearing: Acuity,
    pub smell: Acuity,
}

impl Senses {
    /// How far it notices someone it has a clear line to, in cells (a diagonal
    /// counting as one). Without sight, only someone beside it.
    pub const fn sight_range(self) -> i64 {
        match self.sight {
            Acuity::None => 1,
            Acuity::Poor => 6,
            Acuity::Normal => 12,
            Acuity::Keen => 20,
        }
    }
}

impl CreatureKind {
    /// How wide its eyes see ahead, in degrees: the field of view's cone
    /// (`facing::Field`), from the research's "wide field of view" for prey.
    /// About 120° for people; first guesses (owner, 2026-11-12).
    pub const fn field_of_view(self) -> u16 {
        use CreatureKind::*;
        match self {
            Hare | Horse | Rabbit => 350,
            Deer | Donkey | Mule | Reindeer => 340,
            Antelope | Elk => 340,
            Bison => 330,
            Cattle | Coo | Sheep | WaterBuffalo | Yak => 330,
            Alpaca | BactrianCamel | Dromedary | Goat | Llama => 320,
            Boar | Pig => 310,
            Pigeon | Quail => 340,
            Duck | MuscovyDuck | Goose | MuteSwan => 320,
            Chicken | Guineafowl | Turkey => 300,
            // Crows and ravens see widely; hunters' eyes face forwards, an
            // owl's most of all; a bat's small eyes see little either way.
            Crow | Raven | Vulture => 300,
            Eagle | Hawk => 220,
            Owl => 140,
            Bat => 280,
            Minotaur => 240,
            Fox | Wolf => 240,
            Hyena | Jackal | WildDog => 240,
            // Eyes to the front, for judging a spring.
            Bear => 220,
            Leopard | Lion | Lynx | Tiger => 200,
            // Compound eyes round the head.
            GiantAnt => 270,
            // A spider's eight eyes look every way; a scorpion's few, up
            // on its head.
            GiantSpider => 300,
            GiantScorpion => 240,
            // A beetle's eyes either side of its head; a centipede's few, weak.
            GiantBeetle => 260,
            GiantCentipede => 200,
            // Eyes on the sides of the head; a crocodile's set high and forwards.
            Crocodile => 260,
            // A dragon's brows look ahead, a hunter's.
            Dragon | Drake | Wyrm | Wyvern => 240,
            GiantLizard | Tortoise => 300,
            // A snake's eyes on the sides of its head.
            Python | Viper => 280,
            // No eyes, no front: an ooze or a slime feels all round it.
            Ooze | Slime => 350,
            // One great eye looking ahead: its gaze holds only what is in front.
            FloatingEye => 140,
            // Eyes on the sides of the head; a shark's a little forwards.
            Fish | Eel => 300,
            Shark => 260,
            Birdfolk | Drider | Lizardfolk => 180,
            Beggar | Centaur | Dwarf | Elf | Giant | Goblin | Halfling | Human | Kobold | Orc
            | ScorpionMan => 120,
        }
    }

    /// How well it senses what is round it.
    pub const fn senses(self) -> Senses {
        use Acuity::{Keen, Normal, Poor};
        use CreatureKind::*;
        const fn senses(sight: Acuity, dark: DarkSight, hearing: Acuity, smell: Acuity) -> Senses {
            Senses {
                sight,
                dark,
                hearing,
                smell,
            }
        }
        match self {
            Beggar | Human => senses(Normal, DarkSight::None, Normal, Poor),
            Birdfolk => senses(Keen, DarkSight::None, Normal, Poor),
            Cattle | Coo | Donkey | Goat | Hare | Mule | Rabbit => {
                senses(Normal, DarkSight::Low, Keen, Keen)
            }
            BactrianCamel | Dromedary => senses(Normal, DarkSight::Low, Normal, Keen),
            Alpaca | Llama => senses(Normal, DarkSight::Low, Keen, Normal),
            Deer | Reindeer => senses(Normal, DarkSight::Dark, Keen, Keen),
            Boar => senses(Poor, DarkSight::Dark, Keen, Keen),
            Pig => senses(Poor, DarkSight::Low, Keen, Keen),
            Sheep => senses(Normal, DarkSight::Low, Keen, Normal),
            WaterBuffalo | Yak => senses(Normal, DarkSight::Low, Normal, Keen),
            Centaur => senses(Keen, DarkSight::None, Normal, Normal),
            Chicken | Duck | MuscovyDuck | Quail => senses(Normal, DarkSight::None, Normal, Poor),
            Goose | MuteSwan => senses(Keen, DarkSight::None, Keen, Poor),
            Guineafowl => senses(Keen, DarkSight::None, Keen, Poor),
            Pigeon | Turkey => senses(Keen, DarkSight::None, Normal, Poor),
            Drider | Dwarf | ScorpionMan => senses(Normal, DarkSight::Dark, Normal, Normal),
            Elf => senses(Keen, DarkSight::Low, Keen, Normal),
            Giant | Lizardfolk => senses(Normal, DarkSight::None, Normal, Normal),
            Goblin => senses(Normal, DarkSight::Dark, Keen, Normal),
            Halfling => senses(Normal, DarkSight::None, Keen, Normal),
            Horse => senses(Normal, DarkSight::Low, Keen, Keen),
            Kobold | Orc => senses(Normal, DarkSight::Dark, Normal, Keen),
            Minotaur => senses(Normal, DarkSight::Low, Normal, Keen),
            Fox | Wolf => senses(Keen, DarkSight::Dark, Keen, Keen),
            // Hunters' eyes see farthest; an owl sees and hears in the dark;
            // a vulture also smells the dead; a bat finds its way by ear.
            Crow | Raven => senses(Keen, DarkSight::None, Keen, Poor),
            Eagle | Hawk => senses(Keen, DarkSight::None, Normal, Poor),
            Owl => senses(Keen, DarkSight::Dark, Keen, Poor),
            Vulture => senses(Keen, DarkSight::None, Normal, Normal),
            Bat => senses(Poor, DarkSight::Dark, Keen, Normal),
            // A crocodile sees well by night and feels the water move; a
            // monitor tastes the air with its tongue; a tortoise barely hears.
            Crocodile => senses(Normal, DarkSight::Dark, Keen, Normal),
            GiantLizard => senses(Normal, DarkSight::None, Normal, Keen),
            // A dragon sees, hears and smells as well as anything alive.
            Dragon => senses(Keen, DarkSight::Dark, Keen, Keen),
            // A drake or a wyrm follows its nose, and gets by in a cave's gloom.
            Drake | Wyrm => senses(Normal, DarkSight::Low, Normal, Keen),
            // A wyvern hunts by eye from the air, as an eagle does.
            Wyvern => senses(Keen, DarkSight::Low, Normal, Normal),
            Tortoise => senses(Normal, DarkSight::None, Poor, Normal),
            // Snakes barely hear, taste the air with their tongues, and find
            // warm bodies in the dark by their heat pits.
            Python | Viper => senses(Poor, DarkSight::Dark, Poor, Keen),
            // No eyes: oozes and slimes feel light and warmth on their skin,
            // the same in the dark, and the floor shake as anyone comes.
            Ooze | Slime => senses(Poor, DarkSight::Dark, Normal, Normal),
            // All eye: keen in the dark, with barely any ears or nose.
            FloatingEye => senses(Keen, DarkSight::Dark, Poor, Poor),
            // Grazers of the open: antelope see far; a bison barely sees but
            // smells and hears well.
            Antelope => senses(Keen, DarkSight::Low, Keen, Keen),
            Bison => senses(Poor, DarkSight::Low, Keen, Keen),
            Elk => senses(Normal, DarkSight::Low, Keen, Keen),
            Hyena | Jackal => senses(Normal, DarkSight::Dark, Keen, Keen),
            WildDog => senses(Normal, DarkSight::Low, Keen, Keen),
            // Poor eyes and a nose that carries for miles.
            Bear => senses(Normal, DarkSight::Low, Keen, Keen),
            Leopard | Lion | Lynx | Tiger => senses(Keen, DarkSight::Dark, Keen, Normal),
            // Weak eyes, a keen nose (its antennae) and feeling the ground shake.
            GiantAnt => senses(Poor, DarkSight::Dark, Normal, Keen),
            // Both feel the ground and air shake through their legs and hairs
            // better than they see.
            GiantSpider => senses(Normal, DarkSight::Dark, Keen, Normal),
            GiantScorpion => senses(Poor, DarkSight::Dark, Keen, Normal),
            // Both feel their way by antennae and legs; a centipede barely sees.
            GiantBeetle => senses(Poor, DarkSight::Dark, Normal, Keen),
            GiantCentipede => senses(Poor, DarkSight::Dark, Keen, Keen),
            // Fish feel the water move along their sides; an eel hunts by
            // night and by smell; a shark smells blood from far off.
            Fish => senses(Normal, DarkSight::Low, Keen, Normal),
            Eel => senses(Poor, DarkSight::Dark, Keen, Keen),
            Shark => senses(Normal, DarkSight::Low, Keen, Keen),
        }
    }
}
