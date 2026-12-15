//! Creature kinds as values for language files: `creature-<kind>`, rendered
//! with `$count` so each language picks its plural form.

use crate::creature::CreatureKind;
use crate::lang::Selector;

impl Selector for CreatureKind {
    fn fact(&self) -> &'static str {
        "creature"
    }

    fn key(&self) -> &'static str {
        use CreatureKind::*;
        match self {
            Alpaca => "alpaca",
            BactrianCamel => "bactrian-camel",
            Beggar => "beggar",
            Birdfolk => "birdfolk",
            Cattle => "cattle",
            Centaur => "centaur",
            Crocodile => "crocodile",
            GiantLizard => "giant-lizard",
            Tortoise => "tortoise",
            Python => "python",
            Viper => "viper",
            Ooze => "ooze",
            Slime => "slime",
            FloatingEye => "floating-eye",
            Chicken => "chicken",
            Coo => "coo",
            Donkey => "donkey",
            Drider => "drider",
            Dromedary => "dromedary",
            Duck => "duck",
            Dwarf => "dwarf",
            Elf => "elf",
            Giant => "giant",
            GiantAnt => "giant-ant",
            GiantScorpion => "giant-scorpion",
            GiantSpider => "giant-spider",
            GiantBeetle => "giant-beetle",
            GiantCentipede => "giant-centipede",
            Antelope => "antelope",
            Bear => "bear",
            Bison => "bison",
            Elk => "elk",
            Hyena => "hyena",
            Jackal => "jackal",
            WildDog => "wild-dog",
            Boar => "boar",
            Leopard => "leopard",
            Lion => "lion",
            Lynx => "lynx",
            Tiger => "tiger",
            Deer => "deer",
            Fox => "fox",
            Hare => "hare",
            Goat => "goat",
            Goblin => "goblin",
            Goose => "goose",
            Guineafowl => "guineafowl",
            Halfling => "halfling",
            Horse => "horse",
            Human => "human",
            Kobold => "kobold",
            Lizardfolk => "lizardfolk",
            Llama => "llama",
            Minotaur => "minotaur",
            Mule => "mule",
            MuscovyDuck => "muscovy-duck",
            Orc => "orc",
            Pig => "pig",
            Pigeon => "pigeon",
            Quail => "quail",
            Rabbit => "rabbit",
            Reindeer => "reindeer",
            ScorpionMan => "scorpion-man",
            Sheep => "sheep",
            Turkey => "turkey",
            WaterBuffalo => "water-buffalo",
            Wolf => "wolf",
            Yak => "yak",
        }
    }
}
