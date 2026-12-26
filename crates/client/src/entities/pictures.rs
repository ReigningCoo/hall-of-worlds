//! Which picture stands for each kind of creature on its token, and how big.

use shared::creature::CreatureKind;

use crate::common::TokenSize;

/// The picture for a kind of creature.
pub(super) fn picture(kind: CreatureKind) -> &'static str {
    match kind {
        // (No centaur, dwarf, light elf, goblin, minotaur or birdfolk among the pictures
        // yet.)
        CreatureKind::Centaur
        | CreatureKind::Human
        | CreatureKind::Dwarf
        | CreatureKind::Elf
        | CreatureKind::Goblin
        | CreatureKind::Minotaur
        | CreatureKind::Birdfolk => "monsters/humanfighter.png",
        CreatureKind::Beggar => "monsters/humandruid01.png",
        // (No sheep, goat, pig, buffalo or yak among the pictures yet.)
        CreatureKind::Cattle
        | CreatureKind::Coo
        | CreatureKind::Goat
        | CreatureKind::Pig
        | CreatureKind::Boar
        | CreatureKind::Sheep
        | CreatureKind::WaterBuffalo
        | CreatureKind::Bison
        | CreatureKind::Yak => "monsters/cowright.png",
        // (No rabbit, hare, other kept bird, wild bird or bat among the pictures
        // yet.)
        CreatureKind::Chicken
        | CreatureKind::Rabbit
        | CreatureKind::Hare
        | CreatureKind::Duck
        | CreatureKind::MuscovyDuck
        | CreatureKind::Goose
        | CreatureKind::MuteSwan
        | CreatureKind::Turkey
        | CreatureKind::Guineafowl
        | CreatureKind::Pigeon
        | CreatureKind::Quail
        | CreatureKind::Crow
        | CreatureKind::Raven
        | CreatureKind::Hawk
        | CreatureKind::Eagle
        | CreatureKind::Owl
        | CreatureKind::Vulture
        | CreatureKind::Bat => "monsters/chicken1.png",
        CreatureKind::Drider | CreatureKind::GiantSpider => "monsters/spiderblack.png",
        // (No ant among the pictures yet; its model stands on the token anyway.)
        CreatureKind::GiantAnt | CreatureKind::GiantBeetle | CreatureKind::GiantCentipede => {
            "monsters/spiderblack.png"
        }
        CreatureKind::Giant => "monsters/gianthill.png",
        // (No donkey, mule, camel, llama, alpaca, reindeer, deer, antelope or
        // elk among the pictures yet.)
        CreatureKind::Horse
        | CreatureKind::Donkey
        | CreatureKind::Mule
        | CreatureKind::Dromedary
        | CreatureKind::BactrianCamel
        | CreatureKind::Llama
        | CreatureKind::Alpaca
        | CreatureKind::Reindeer
        | CreatureKind::Deer
        | CreatureKind::Antelope
        | CreatureKind::Elk => "monsters/horse01.png",
        CreatureKind::Kobold => "monsters/koboldfighter.png",
        CreatureKind::Halfling => "monsters/halflingfighter.png",
        // (No crocodile, dragon, drake, wyvern, monitor or tortoise among the pictures yet.)
        CreatureKind::Lizardfolk
        | CreatureKind::Crocodile
        | CreatureKind::Dragon
        | CreatureKind::Drake
        | CreatureKind::Wyrm
        | CreatureKind::Wyvern
        | CreatureKind::GiantLizard
        | CreatureKind::Tortoise
        | CreatureKind::Python
        | CreatureKind::Viper => "monsters/lizardgreen.png",
        // (No fish, eel or shark among the pictures yet; its model swims on
        // the token anyway.)
        CreatureKind::Fish | CreatureKind::Eel | CreatureKind::Shark => "monsters/lizardgreen.png",
        CreatureKind::Orc => "monsters/orcfighter.png",
        // (No ooze, slime or floating eye among the pictures yet; its model
        // stands on the token anyway.)
        CreatureKind::Ooze | CreatureKind::Slime | CreatureKind::FloatingEye => {
            "monsters/spiderblack.png"
        }
        CreatureKind::ScorpionMan | CreatureKind::GiantScorpion => "monsters/scorpionbrown.png",
        // (No fox, bear, cat, jackal or hyena among the pictures yet.)
        CreatureKind::Wolf
        | CreatureKind::Fox
        | CreatureKind::Bear
        | CreatureKind::Lynx
        | CreatureKind::Lion
        | CreatureKind::Tiger
        | CreatureKind::Leopard
        | CreatureKind::WildDog
        | CreatureKind::Jackal
        | CreatureKind::Hyena => "monsters/doggrey.png",
    }
}

/// How big a kind of creature's picture is drawn.
pub(super) fn picture_size(kind: CreatureKind) -> TokenSize {
    match kind {
        CreatureKind::Chicken
        | CreatureKind::Duck
        | CreatureKind::MuscovyDuck
        | CreatureKind::Goose
        | CreatureKind::MuteSwan
        | CreatureKind::Turkey
        | CreatureKind::Guineafowl
        | CreatureKind::Pigeon
        | CreatureKind::Quail
        | CreatureKind::Crow
        | CreatureKind::Raven
        | CreatureKind::Hawk
        | CreatureKind::Eagle
        | CreatureKind::Owl
        | CreatureKind::Vulture
        | CreatureKind::Bat
        | CreatureKind::Goat
        | CreatureKind::Pig
        | CreatureKind::Sheep
        | CreatureKind::Fox
        | CreatureKind::Hare
        | CreatureKind::Lynx
        | CreatureKind::WildDog
        | CreatureKind::Jackal
        | CreatureKind::Fish
        | CreatureKind::Eel => TokenSize::Small,
        CreatureKind::Giant
        | CreatureKind::Minotaur
        | CreatureKind::Bear
        | CreatureKind::Lion
        | CreatureKind::Tiger
        | CreatureKind::Bison
        | CreatureKind::Elk
        | CreatureKind::Crocodile
        | CreatureKind::Dragon
        | CreatureKind::Drake
        | CreatureKind::Wyrm
        | CreatureKind::Wyvern
        | CreatureKind::Shark => TokenSize::Large,
        _ => TokenSize::Default,
    }
}
