//! `Choice`: what a mob may do about someone it sees, and its scores.

use shared::id::Id;

use super::super::{ATTACK_GAP, Doing, FRIENDLY_GAP};

/// One thing a mob may do about someone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Choice {
    /// Go after them to fight.
    Attack(Id),
    /// Come over, friendly.
    Approach(Id),
    /// Stand between them and its home.
    Guard(Id),
    /// Keep away from them.
    Flee(Id),
    /// Go for the bag on the ground here, to take what it wants (`desire.rs`).
    Take(shared::spot::Spot),
    /// Cast a spell it knows (its place among them, `MobMagic::spells`) at
    /// someone, itself too: chosen in its turn (`cast`), never as what it does.
    Cast { spell: u8, at: Id },
    /// Drink a potion from a stack it carries (`drink`): chosen in its turn,
    /// never as what it does.
    Drink(Id),
}

impl Choice {
    /// What a mob doing this has chosen, if anything: going after, following or
    /// tracking someone as an enemy is attacking them.
    pub(crate) fn of(doing: &Doing) -> Option<Self> {
        match *doing {
            Doing::Going { after, gap, .. } if gap == FRIENDLY_GAP => Some(Self::Approach(after)),
            Doing::Going { after, gap, .. }
            | Doing::Following { after, gap, .. }
            | Doing::Tracking { after, gap, .. }
                if gap == ATTACK_GAP =>
            {
                Some(Self::Attack(after))
            }
            Doing::Guarding { against, .. } => Some(Self::Guard(against)),
            Doing::Fleeing { from, .. } | Doing::Breakout { from, .. } => Some(Self::Flee(from)),
            Doing::Taking { at, .. } => Some(Self::Take(at)),
            _ => None,
        }
    }

    /// Who it is about: nobody for a bag.
    pub(crate) fn who(self) -> Option<Id> {
        match self {
            Self::Attack(id) | Self::Approach(id) | Self::Guard(id) | Self::Flee(id) => Some(id),
            Self::Cast { at, .. } => Some(at),
            Self::Take(_) | Self::Drink(_) => None,
        }
    }

    /// What it is called in Inspect.
    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Attack(_) => "Attack",
            Self::Approach(_) => "Approach",
            Self::Guard(_) => "Guard",
            Self::Flee(_) => "Flee",
            Self::Take(_) => "Take",
            Self::Cast { .. } => "Cast",
            Self::Drink(_) => "Drink",
        }
    }

    /// What a mob does for it from `tick`, someone last seen at `at`. A cast
    /// is begun in its turn and changes nothing it does: it goes on as it was
    /// told, its target last seen at `at`. A drink is never chosen this way.
    pub(crate) fn doing(self, at: (i64, i64), tick: u64) -> Doing {
        match self {
            Self::Drink(_) => Doing::Idle,
            Self::Cast { at: after, .. } => Doing::Going {
                after,
                last_seen: at,
                gap: ATTACK_GAP,
            },
            Self::Attack(after) => Doing::Going {
                after,
                last_seen: at,
                gap: ATTACK_GAP,
            },
            Self::Approach(after) => Doing::Going {
                after,
                last_seen: at,
                gap: FRIENDLY_GAP,
            },
            Self::Guard(against) => Doing::Guarding {
                against,
                last_seen: at,
            },
            Self::Flee(from) => Doing::Fleeing {
                from,
                struck: false,
            },
            Self::Take(at) => Doing::Taking { at, since: tick },
        }
    }
}

/// A choice and how strongly the mob wants it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Scored {
    pub choice: Choice,
    pub score: i32,
}

/// A mob's choices as last scored, for Inspect: every option, its fear then,
/// and what it chose (`None`: it carried on).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Scores {
    pub options: Vec<Scored>,
    pub fear: i32,
    pub chosen: Option<Choice>,
}

impl Scores {
    /// Takes `new`'s, keeping the casts and drinks last scored in its turns
    /// (`cast`, `drink`).
    pub(crate) fn replace(&mut self, new: Self) {
        let in_turn = self.in_turn().copied().collect::<Vec<_>>();
        *self = new;
        self.options.extend(in_turn);
    }

    /// Takes `casts` in place of the casts scored before.
    pub(crate) fn set_casts(&mut self, casts: impl IntoIterator<Item = Scored>) {
        self.options
            .retain(|option| !matches!(option.choice, Choice::Cast { .. }));
        self.options.extend(casts);
    }

    /// Takes `drinks` in place of the drinks scored before.
    pub(crate) fn set_drinks(&mut self, drinks: impl IntoIterator<Item = Scored>) {
        (self.options).retain(|option| !matches!(option.choice, Choice::Drink(_)));
        self.options.extend(drinks);
    }

    fn in_turn(&self) -> impl Iterator<Item = &Scored> {
        (self.options.iter())
            .filter(|option| matches!(option.choice, Choice::Cast { .. } | Choice::Drink(_)))
    }
}
