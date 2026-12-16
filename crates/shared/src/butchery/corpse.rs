//! `Corpse`: what a dead animal holds, part by part, and what one taker
//! would get of each (`offers`).

use serde::{Deserialize, Serialize};

use super::naming::meat_quality;
use super::weights::{body_grams, cuts, grams};
use super::{Condition, Piece, Taking};
use crate::id::Id;
use crate::livestock::{Carcass, OUT_OF, Parts, stone_chance};

/// Rolls for whether a stone is there, and which cut name a cut has.
const STONE_ROLL: i64 = 0x570e;
const CUT_ROLL: i64 = 0xc07;

/// One part still in a corpse, by its place in the list (`slot`), which
/// stays the same as others are taken.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CorpsePart {
    pub slot: u8,
    pub piece: Piece,
    pub grams: u32,
}

/// A dead animal's parts not yet taken.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Corpse {
    /// The animal's own id, which its rolls go by.
    pub id: Id,
    /// The animal's key (`Carcass::of_key`).
    pub animal: String,
    pub young: bool,
    pub parts: Vec<CorpsePart>,
    /// The colour of the animal's coat (or skin), which its hide and the
    /// like keep (`with_coat`); none in older saves.
    #[serde(default)]
    pub coat: Option<[u8; 3]>,
}

/// One part as one taker sees it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PartOffer {
    pub slot: u8,
    pub piece: Piece,
    pub grams: u32,
    /// Its name at the quality they would take it at (its worst if beyond them).
    pub name: String,
    pub taking: Taking,
}

impl Corpse {
    /// Everything an animal (`id`, its live `weight` in grams, in this
    /// `condition`) holds: its meat in cuts, its hide, every organ it may
    /// have (a stone only if its roll says so; never blood, which wants a
    /// bottle), its fats (not those rendered from others) and other parts.
    pub fn new(animal: &Carcass, id: Id, weight: u32, condition: Condition) -> Self {
        let young = condition.young;
        let body = body_grams(weight, young);
        let mut pieces: Vec<(Piece, u32)> = Vec::new();
        let (count, each) = cuts(body, animal.class);
        pieces.extend((0..count).map(|_| (Piece::Meat, each)));
        if animal.hide.is_some() {
            pieces.push((Piece::Hide, grams(&Piece::Hide, body, false)));
        }
        let parts = Parts::built_in();
        for (at, organ) in parts.organs.iter().enumerate() {
            let rolled = id.seed().at(&[STONE_ROLL, at as i64]) % u64::from(OUT_OF);
            let there = !organ.stone || rolled < u64::from(stone_chance(organ.base));
            if organ.comes_from_carcass(animal)
                && condition.allows(organ.only)
                && !organ.bottled
                && there
            {
                let piece = Piece::Organ(organ.key.clone());
                pieces.push((piece.clone(), grams(&piece, body, organ.stone)));
            }
        }
        for fat in parts
            .fats_for(*animal)
            .filter(|fat| fat.rendered_from.is_none())
        {
            let piece = Piece::Fat(fat.key.clone());
            pieces.push((piece.clone(), grams(&piece, body, false)));
        }
        for other in parts
            .others_for(*animal)
            .filter(|p| condition.allows(p.only))
        {
            let piece = Piece::Other(other.key.clone());
            pieces.push((piece.clone(), grams(&piece, body, false)));
        }
        let parts = pieces.into_iter().enumerate();
        Self {
            id,
            animal: animal.key.to_owned(),
            young,
            parts: parts
                .map(|(slot, (piece, grams))| CorpsePart {
                    slot: slot.min(usize::from(u8::MAX)) as u8,
                    piece,
                    grams,
                })
                .collect(),
            coat: None,
        }
    }

    /// The same with the animal's coat (or skin) colour, for its parts.
    pub fn with_coat(self, coat: Option<[u8; 3]>) -> Self {
        Self { coat, ..self }
    }

    /// Each part left as someone with this Butchery percent would take it.
    pub fn offers(&self, butchery: u8) -> Vec<PartOffer> {
        (self.parts.iter())
            .filter_map(|part| self.offer(part.slot, butchery))
            .collect()
    }

    /// One part left, as someone with this Butchery percent would take it;
    /// `None` if it has gone (or the animal is unknown).
    pub fn offer(&self, slot: u8, butchery: u8) -> Option<PartOffer> {
        let part = self.parts.iter().find(|part| part.slot == slot)?;
        let animal = Carcass::of_key(&self.animal)?;
        let range = part.piece.range(&animal, self.young);
        let mut taking = Taking::of(butchery, part.piece.requirement(self.young), range);
        if let (Piece::Meat, Taking::At(quality)) = (&part.piece, taking) {
            taking = Taking::At(meat_quality(&animal, quality));
        }
        let shown = taking.quality().unwrap_or(range.0);
        let hash = self.id.seed().at(&[CUT_ROLL, i64::from(slot)]);
        Some(PartOffer {
            slot,
            piece: part.piece.clone(),
            grams: part.grams,
            name: part.piece.name(&animal, self.young, shown, hash),
            taking,
        })
    }

    /// Takes a part out for good.
    pub fn take(&mut self, slot: u8) -> Option<CorpsePart> {
        let at = self.parts.iter().position(|part| part.slot == slot)?;
        Some(self.parts.remove(at))
    }

    pub fn is_empty(&self) -> bool {
        self.parts.is_empty()
    }

    /// A body with nothing to butcher (a person's, or a creature with no
    /// carcass), kept only for what it holds: no animal, no parts.
    pub fn bare(id: Id) -> Self {
        Corpse {
            id,
            animal: String::new(),
            young: false,
            parts: Vec::new(),
            coat: None,
        }
    }
}
