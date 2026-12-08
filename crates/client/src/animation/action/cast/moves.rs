//! A cast's moves from its beats (`shared::spell::beats`): each where sends
//! what it carries, gathered first by a flourish of the effect it carries
//! (the first effect step after it); an effect step that comes straight after
//! a where lands with it, one on its own (a spell on oneself, or after
//! another effect step) is its own flourish, finished where it is.

use shared::spell::{Beat, Effect, Where};

/// How the hands gather a spell's power, by the effect (owner, 2026-12-07:
/// superhero and martial arts films).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Gather {
    /// Fists pulled back to the hips.
    Fire,
    /// Hands flowing in circles.
    Water,
    /// Arms sweeping arcs.
    Air,
    /// Arms raised, a knee lifted to stamp.
    Earth,
    /// Curse and Poison: clawing pulls.
    Claw,
    /// Heal, Blessing and Mana: open palms.
    Palms,
    /// Hands crossed, to be pulled apart.
    Void,
    /// A hand raised high.
    Light,
    /// Identify, Illusion and Calm: a hand to the brow, the other waving.
    Mind,
    /// Warding: forearms crossed up as a guard.
    Ward,
    /// Teleport, Haste and Levitate: arms low and out, rising.
    Lift,
    /// No effect: hands held ready.
    Plain,
}

impl Gather {
    pub(super) fn of(effect: Option<Effect>) -> Self {
        let Some(effect) = effect else {
            return Self::Plain;
        };
        match effect {
            Effect::Fire => Self::Fire,
            Effect::Water => Self::Water,
            Effect::Air => Self::Air,
            Effect::Earth => Self::Earth,
            Effect::Curse | Effect::Poison => Self::Claw,
            Effect::Heal | Effect::Blessing | Effect::Mana => Self::Palms,
            Effect::Void => Self::Void,
            Effect::Light => Self::Light,
            Effect::Identify | Effect::Illusion | Effect::Calm => Self::Mind,
            Effect::Warding => Self::Ward,
            Effect::Teleport | Effect::Haste | Effect::Levitate => Self::Lift,
        }
    }
}

/// How a move ends: sent by a where, or a flourish finished.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Release {
    Send(Where),
    Finish(Gather),
}

/// One gesture: gathered, then released as its first beat resolves.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(in crate::animation) struct Move {
    pub(super) gather: Gather,
    pub(super) release: Release,
    /// Straight on from the move before (a where after a where, on the same
    /// tick): sent from where that one ended, never gathered again.
    pub(super) chained: bool,
    /// The beats it stands for, the first releasing it.
    pub(super) beats: Vec<usize>,
}

/// The moves of a cast of `beats`.
pub(in crate::animation) fn moves(beats: &[Beat]) -> Vec<Move> {
    let mut moves: Vec<Move> = Vec::new();
    for (at, beat) in beats.iter().enumerate() {
        let after_send = at > 0 && matches!(beats[at - 1], Beat::Send(_));
        match *beat {
            Beat::Send(place) => {
                let carried = beats[at..].iter().find_map(|beat| match *beat {
                    Beat::Flourish(effect) => Some(effect),
                    Beat::Send(_) => None,
                });
                moves.push(Move {
                    gather: Gather::of(carried.flatten()),
                    release: Release::Send(place),
                    chained: after_send,
                    beats: vec![at],
                });
            }
            Beat::Flourish(_) if after_send => {
                if let Some(last) = moves.last_mut() {
                    last.beats.push(at);
                }
            }
            Beat::Flourish(effect) => {
                let gather = Gather::of(effect);
                moves.push(Move {
                    gather,
                    release: Release::Finish(gather),
                    chained: false,
                    beats: vec![at],
                });
            }
        }
    }
    moves
}
