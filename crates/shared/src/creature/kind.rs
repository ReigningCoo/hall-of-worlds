//! The kinds of creature.

use serde::{Deserialize, Serialize};

use super::Temper;
use crate::behaviour::{Band, Member};
use crate::sheet::{Feeling, Reaction};

/// A kind of creature. Saved by name, so new ones can go anywhere in the list.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize,
)]
pub enum CreatureKind {
    Beggar,
    Alpaca,
    /// An antelope: a swift, horned grazer of the open plains.
    Antelope,
    /// The two-humped camel of cold deserts.
    BactrianCamel,
    /// A bat: a small furred flyer on leather wings, roosting in caves by
    /// day and hunting by night (Bestiary plan PR 18).
    Bat,
    /// A brown bear: huge, shaggy and walking flat-footed.
    Bear,
    Birdfolk,
    /// A bison: the massive, humped wild ox of the plains.
    Bison,
    /// A wild boar: tusked and bristly, its young striped.
    Boar,
    Cattle,
    Centaur,
    Chicken,
    /// A highland cow ("coo" in Scots): shaggy, long-horned, at home in the cold.
    Coo,
    /// A crocodile: a long, armoured ambusher lying in wait at the water's edge.
    Crocodile,
    /// A crow: a black, clever bird of fields and woods.
    Crow,
    /// A red deer: the stags antlered, the fawns spotted.
    Deer,
    Donkey,
    Drider,
    /// The one-humped camel.
    Dromedary,
    /// A dragon: four-legged, winged or long and wingless by its planet, and a flier
    /// either way (`sheet::DragonForm`).
    Dragon,
    /// A drake: a wingless dragon on four strong legs, lairing alone in deep
    /// caves and far-off wilds.
    Drake,
    Duck,
    Dwarf,
    Elf,
    /// An eagle: the great hook-beaked hunter of mountains and open land.
    Eagle,
    /// An eel: long and snake-like, biting from its hole whoever wades near
    /// (Bestiary plan PR 20).
    Eel,
    /// An elk: the great antlered deer of northern woods and meadows.
    Elk,
    /// A fish of a shoal, darting away from anything bigger.
    Fish,
    /// A floating eye: a ball hovering round one great eye whose gaze holds
    /// whoever it looks at still (Bestiary plan PR 16).
    FloatingEye,
    /// A red fox, small with a bushy tail.
    Fox,
    Giant,
    /// A giant ant, living in hives underground by breed and caste.
    GiantAnt,
    /// A giant beetle of caves and forest floors, armoured in its wing cases,
    /// the males horned.
    GiantBeetle,
    /// A giant centipede of caves and damp forests, its venom claws biting.
    GiantCentipede,
    /// A giant lizard: a monitor as long as a man is tall, hunting by its
    /// tongue's taste of the air.
    GiantLizard,
    /// A giant scorpion of the hot deserts: pincers and a venomous sting.
    GiantScorpion,
    /// A giant spider of caves and dark forests, its bite venomous.
    GiantSpider,
    Goat,
    Goblin,
    Goose,
    /// The helmeted guineafowl, kept for eggs and as a noisy watch.
    Guineafowl,
    Halfling,
    /// A hare: a rabbit's kin, bigger and leggier.
    Hare,
    /// A hawk: a quick, hook-beaked hunter of woods and fields.
    Hawk,
    Horse,
    #[default]
    Human,
    /// A spotted hyena: strong-jawed, sloping-backed, hunting and
    /// scavenging in clans.
    Hyena,
    /// A jackal: a small wild dog of dry lands that scavenges.
    Jackal,
    Kobold,
    /// A leopard: a spotted climbing cat; black ones are panthers.
    Leopard,
    /// A lion: the great maned cat of the plains.
    Lion,
    Lizardfolk,
    Llama,
    /// A lynx: a tufted-eared wildcat of northern forests.
    Lynx,
    Minotaur,
    /// A donkey sire's and a horse mare's sterile young.
    Mule,
    /// A mute swan: the great white water bird of ponds, lakes and slow rivers,
    /// swimming on the water in pairs and driving off anyone near its cygnets.
    MuteSwan,
    /// A Muscovy duck: its own kind, sharing the duck's livestock row.
    MuscovyDuck,
    /// An ooze: a tall, slumping column of acid jelly, keeping a rough shape.
    Ooze,
    Orc,
    /// An owl: a soft-feathered hunter of the night.
    Owl,
    Pig,
    Pigeon,
    /// A python: a great constrictor, gripping with its teeth and squeezing in
    /// its coils.
    Python,
    Quail,
    Rabbit,
    /// A raven: the crow's bigger kin, of cliffs and wild places.
    Raven,
    Reindeer,
    ScorpionMan,
    /// A shark: a hunter of the open sea.
    Shark,
    Sheep,
    /// A slime: a low, spreading puddle of acid jelly, barely off the ground.
    Slime,
    /// A tiger: the great striped cat of jungles and forests.
    Tiger,
    /// A giant tortoise: slow, long-lived and shut in its shell.
    Tortoise,
    Turkey,
    /// A viper: a thick, venomous snake lying in wait.
    Viper,
    /// A vulture: a bald-headed scavenger, circling high over the dead.
    Vulture,
    WaterBuffalo,
    /// A wild dog: running in packs across the plains.
    WildDog,
    Wolf,
    /// A wyrm: a huge dragon with no legs or wings, living in deep caves and by wild
    /// water, that bites and then squeezes in its coils. It never breathes.
    Wyrm,
    /// A wyvern: a dragon's lesser kin on two legs and its folded wings, with a venomous
    /// sting at the end of its tail. It never breathes.
    Wyvern,
    Yak,
}

impl CreatureKind {
    /// How this kind feels about another, to begin with: it likes its own, and a
    /// hostile kind dislikes everyone else.
    pub fn feeling_about(self, other: Self) -> Feeling {
        use CreatureKind::{Beggar, Giant, Kobold};
        match (self, other) {
            // Has nothing against anyone, and hopes.
            (Beggar, _) => Feeling::Neutral,
            (one, two) if one == two => Feeling::Friendly,
            (Giant, Kobold) => Feeling::Unfriendly,
            _ if self.temper() == Temper::Hostile => Feeling::Unfriendly,
            _ => Feeling::Neutral,
        }
    }

    /// How a member of `band` of this kind feels about another kind, to begin
    /// with (Bestiary plan PR 3): as `feeling_about`, but by its band's own
    /// temper where its variant sets one. A band hostile by its own temper
    /// (bandits) dislikes even its own race outside the band.
    pub fn band_feeling_about(self, band: Band, other: Self) -> Feeling {
        let own = Member { kind: self, band }.variant().and_then(|v| v.temper);
        match own {
            None => self.feeling_about(other),
            Some(Temper::Hostile) => Feeling::Unfriendly,
            Some(_) if self == other => Feeling::Friendly,
            Some(_) => Feeling::Neutral,
        }
    }

    /// What this kind does about something it feels this way about, by its
    /// temper (`Temper::reaction`).
    pub fn reaction(self, feeling: Feeling) -> Reaction {
        self.temper().reaction(feeling)
    }
}

impl Temper {
    /// What a creature of this temper does about something it feels this way
    /// about: a timid one keeps away from everyone, friends least (how far is
    /// the server's); a friendly one comes over to anyone it doesn't dislike.
    pub fn reaction(self, feeling: Feeling) -> Reaction {
        match (self, feeling) {
            (_, Feeling::None) => Reaction::Ignore,
            // Even friends are kept a little way off (`server::entities::timid`).
            (Temper::Timid, _) => Reaction::Flee,
            (_, Feeling::Friendly) => Reaction::Approach,
            (Temper::Friendly, Feeling::Neutral) => Reaction::Approach,
            (_, Feeling::Neutral) => Reaction::Ignore,
            (_, Feeling::Unfriendly) => Reaction::Attack,
        }
    }
}
