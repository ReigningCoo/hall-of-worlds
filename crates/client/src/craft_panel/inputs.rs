//! Input boxes (crafting panels plan PR 4, owner 2026-11-28): each step of
//! a crafting panel has one kind of box, taking anything the step can use;
//! a new empty box shows once every box is filled, while the step has room
//! for more. What goes in is kept in order with what it counts as (`K`, the
//! craft's own idea: a herb or an oil, a food or a liquid), so each panel
//! sorts its boxes into the typed fields of its order when sending it.
//!
//! A drop past a limit is refused with a reason (`Refusal`), shown red while
//! aimed with the reason as its tip. A drop on a filled box replaces what is
//! there; one box dragged onto another swaps them (`swap`).

use shared::id::Id;

/// Why a box won't take something, said in its tip while aimed at.
pub type Refusal = &'static str;

/// One box's contents: a stack, how much of it (items, or millilitres),
/// and what it counts as there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Input<K> {
    pub id: Id,
    pub amount: u32,
    pub kind: K,
}

/// A step's filled boxes, in order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Inputs<K>(pub Vec<Input<K>>);

impl<K> Default for Inputs<K> {
    fn default() -> Self {
        Self(Vec::new())
    }
}

impl<K: Copy + PartialEq> Inputs<K> {
    /// How many boxes to show: those filled, and one empty while `room`.
    pub fn shown(&self, room: bool) -> usize {
        self.0.len() + usize::from(room)
    }

    /// What is in box `n`, if it is filled.
    pub fn get(&self, n: usize) -> Option<Input<K>> {
        self.0.get(n).copied()
    }

    /// The inputs counting as `kind`, in order.
    pub fn of(&self, kind: K) -> impl Iterator<Item = Input<K>> + '_ {
        self.0
            .iter()
            .copied()
            .filter(move |input| input.kind == kind)
    }

    /// How many boxes other than box `n` count as `kind`.
    pub fn others_of(&self, kind: K, n: usize) -> usize {
        let others = self.0.iter().enumerate().filter(|(at, _)| *at != n);
        others.filter(|(_, input)| input.kind == kind).count()
    }

    /// Whether box `n` may hold one more `kind` when at most `most` may be
    /// in the step: else `refusal`.
    pub fn room_for(
        &self,
        kind: K,
        n: usize,
        most: usize,
        refusal: Refusal,
    ) -> Result<(), Refusal> {
        match self.others_of(kind, n) < most {
            true => Ok(()),
            false => Err(refusal),
        }
    }

    /// The box holding the stack `id`, if any.
    pub fn find(&self, id: Id) -> Option<usize> {
        self.0.iter().position(|input| input.id == id)
    }

    /// Puts `input` in box `n` (replacing what is there, or after the
    /// rest when `n` is past them), or empties box `n` with `None`.
    pub fn set(&mut self, n: usize, input: Option<Input<K>>) {
        match input {
            Some(input) if n < self.0.len() => self.0[n] = input,
            Some(input) => self.0.push(input),
            None if n < self.0.len() => {
                self.0.remove(n);
            }
            None => {}
        }
    }

    /// Forgets stacks no longer there.
    pub fn retain(&mut self, there: impl Fn(Id) -> bool) {
        self.0.retain(|input| there(input.id));
    }
}

/// Moves box `from`'s contents (as `moved`, counted as it is where it goes)
/// into box `to`, and what was there (as `back`) into `from`: the two swap,
/// or `from` empties when `to` was empty. Boxes are `(step, n)`; `boxes`
/// finds a step's.
pub fn swap<S, K: Copy + PartialEq>(
    steps: &mut [S],
    boxes: impl Fn(&mut S) -> &mut Inputs<K>,
    (from, to): ((usize, usize), (usize, usize)),
    (moved, back): (Input<K>, Option<Input<K>>),
) {
    if from == to || from.0 >= steps.len() || to.0 >= steps.len() {
        return;
    }
    let filled = boxes(&mut steps[to.0]).get(to.1).is_some();
    boxes(&mut steps[to.0]).set(to.1, Some(moved));
    match (filled, back) {
        (true, Some(back)) => boxes(&mut steps[from.0]).set(from.1, Some(back)),
        // Pushed after the rest first, so `from` is still where it was.
        _ => boxes(&mut steps[from.0]).set(from.1, None),
    }
}
