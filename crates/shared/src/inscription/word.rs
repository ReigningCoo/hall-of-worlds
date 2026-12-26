//! The words runes are: 12 doing words and 20 things (owner).

/// The doing words, in the order of the owner's table.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Doing {
    Os,
    Rad,
    Gyfu,
    Wynn,
    Nyd,
    Ger,
    Peorth,
    Eolh,
    Tiw,
    Ethel,
    Daeg,
    Cweorth,
}

/// The things, in the order of the owner's table.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Thing {
    Cen,
    Haegl,
    Is,
    Sigel,
    Lagu,
    Ear,
    Stan,
    Feoh,
    Ur,
    Eh,
    Mann,
    Ing,
    Ior,
    Thorn,
    Eoh,
    Beorc,
    Ac,
    Yr,
    Gar,
    Calc,
}

/// What a rune is as a word.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Word {
    Doing(Doing),
    Thing(Thing),
}

const fn does(word: Doing) -> Word {
    Word::Doing(word)
}

const fn thing(word: Thing) -> Word {
    Word::Thing(word)
}

/// Each rune's word, in `hall::RUNES`' order.
const WORDS: [Word; 32] = [
    thing(Thing::Feoh),
    thing(Thing::Ur),
    thing(Thing::Thorn),
    does(Doing::Os),
    does(Doing::Rad),
    thing(Thing::Cen),
    does(Doing::Gyfu),
    does(Doing::Wynn),
    thing(Thing::Haegl),
    does(Doing::Nyd),
    thing(Thing::Is),
    does(Doing::Ger),
    thing(Thing::Eoh),
    does(Doing::Peorth),
    does(Doing::Eolh),
    thing(Thing::Sigel),
    does(Doing::Tiw),
    thing(Thing::Beorc),
    thing(Thing::Eh),
    thing(Thing::Mann),
    thing(Thing::Lagu),
    thing(Thing::Ing),
    does(Doing::Ethel),
    does(Doing::Daeg),
    thing(Thing::Ac),
    thing(Thing::Yr),
    thing(Thing::Ior),
    thing(Thing::Ear),
    thing(Thing::Gar),
    thing(Thing::Calc),
    does(Doing::Cweorth),
    thing(Thing::Stan),
];

impl Word {
    /// What a rune (its index in `hall::RUNES`) is. `None` for what isn't one.
    pub fn of(rune: u8) -> Option<Self> {
        WORDS.get(usize::from(rune)).copied()
    }

    /// Its rune, as an index in `hall::RUNES`.
    pub fn rune(self) -> u8 {
        let at = WORDS.iter().position(|&word| word == self);
        at.expect("every word is in the table") as u8
    }
}
