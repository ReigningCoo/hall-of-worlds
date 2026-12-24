//! What one side puts in a trade (owner, 2026-12-17): a share of what is
//! carried, which stays carried and can still be moved, stacked and sorted
//! until the trade is done. An item by its own id, even from inside a stack
//! (never what lies above it), or a number from a counted stack.
//! `follow_shares` keeps a trade's shares on what they were once the
//! inventory changes: a counted stack merged into a look-alike is followed
//! there, and what has really gone drops out.

use serde::{Deserialize, Serialize};

use crate::id::Id;
use crate::item::{Inventory, Item, Placed};

/// One thing in a trade: `item` alone (a stack's member, never what is above
/// it), or `count` of a counted stack (1 for anything else).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Share {
    pub item: Id,
    pub count: u32,
}

impl Share {
    /// One item, or one of a counted stack.
    pub fn one(item: Id) -> Self {
        Self { item, count: 1 }
    }

    /// This share of `item`: it alone, without what is above it, and as many
    /// as the share's.
    fn of(self, item: &Item) -> Item {
        let mut alone = item.clone();
        alone.above.clear();
        if alone.is_counted() {
            alone.count = self.count;
        }
        alone
    }

    /// This share among things told of by the server (the other side's), also
    /// one inside a stack.
    pub fn among(self, items: &[Item]) -> Option<Item> {
        let mut members = items.iter().flat_map(Item::members);
        members
            .find(|one| one.id == self.item)
            .map(|one| self.of(one))
    }

    /// All of `item` as it lies: each member of a stack, or the whole count
    /// of a counted one.
    pub fn whole(item: &Item) -> Vec<Self> {
        match item.is_counted() {
            true => vec![Self {
                item: item.id,
                count: item.count,
            }],
            false => item.members().map(|one| Self::one(one.id)).collect(),
        }
    }
}

impl Inventory {
    /// A carried item by its own id, also when it is stacked on another
    /// (with what is above it, for a stack's bottom).
    pub fn member(&self, id: Id) -> Option<&Item> {
        self.find(id).or_else(|| {
            every_carried(self).find_map(|item| item.above.iter().find(|one| one.id == id))
        })
    }

    /// A share as it would be handed over: the member alone, or the counted
    /// stack's part. `None` if it isn't carried, or not that many.
    pub fn share_of(&self, share: Share) -> Option<Item> {
        let item = self
            .member(share.item)
            .filter(|_| !self.in_bin(share.item))?;
        if share.count == 0 || (item.is_counted() && share.count > item.count) {
            return None;
        }
        if !item.is_counted() && share.count != 1 {
            return None;
        }
        Some(share.of(item))
    }

    /// A share taken out of what is carried (with all in it): lifted out of
    /// its stack first (`lift_share`). `None`, and nothing changed, if it
    /// can't be.
    pub fn take_share(&mut self, share: Share, new_id: &mut impl FnMut() -> Id) -> Option<Item> {
        let mut trial = self.clone();
        let id = trial.lift_share(share, new_id)?;
        let taken = trial.hand_over(id)?;
        *self = trial;
        Some(taken)
    }

    /// A share made a thing of its own, lying where its stack does (as
    /// `lift_part`): out of the stack it is in, or split off a counted one
    /// (its id from `new_id`). Its id, or `None`, and nothing changed.
    pub fn lift_share(&mut self, share: Share, new_id: &mut impl FnMut() -> Id) -> Option<Id> {
        self.share_of(share)?;
        let whole = self.member(share.item)?;
        if whole.is_counted() {
            return match share.count < whole.count {
                true => self.lift_count(share.item, share.count, new_id),
                false => Some(share.item),
            };
        }
        match stack_of(self, share.item) {
            Some(stack) => self.lift_group(stack, &[share.item]),
            None => Some(share.item),
        }
    }
}

/// `shares` again after what is carried changed from `before` to `after`,
/// one for each, in order: `None` for one that has gone, been locked or
/// joined an earlier one. A counted share whose stack merged into a look-alike follows it
/// there; counts are kept within what is carried.
pub fn follow_shares(
    shares: &[Share],
    before: &Inventory,
    after: &Inventory,
) -> Vec<Option<Share>> {
    let mut followed: Vec<Option<Share>> = Vec::with_capacity(shares.len());
    for share in shares {
        let to = match after.member(share.item) {
            Some(_) => Some(share.item),
            None => (before.member(share.item))
                .filter(|was| was.is_counted())
                .and_then(|was| merged_into(was, after, &followed)),
        };
        // Locked since it was put in: it drops out (companions' home PR 2).
        let to = to.filter(|&to| !after.member(to).is_some_and(Item::holds_locked));
        let Some(to) = to else {
            followed.push(None);
            continue;
        };
        // A member is one, whatever is above it; a counted stack its count.
        let carried = after.member(to).map_or(0, |item| item.count);
        let claimed: u32 = (followed.iter().flatten())
            .filter(|other| other.item == to)
            .map(|other| other.count)
            .sum();
        let count = share.count.min(carried.saturating_sub(claimed));
        let counted = after.member(to).is_some_and(Item::is_counted);
        let earlier = (followed.iter_mut().flatten()).find(|other| other.item == to);
        match earlier {
            // Two shares of one counted stack: the earlier takes both.
            Some(other) if count > 0 && counted => {
                other.count += count;
                followed.push(None);
            }
            _ if count == 0 => followed.push(None),
            _ => followed.push(Some(Share { item: to, count })),
        }
    }
    followed
}

/// The carried counted stack looking like `was` with some of it not yet
/// claimed by a share: where a merged stack went.
fn merged_into(was: &Item, after: &Inventory, followed: &[Option<Share>]) -> Option<Id> {
    let claimed = |id: Id| -> u32 {
        (followed.iter().flatten())
            .filter(|share| share.item == id)
            .map(|share| share.count)
            .sum()
    };
    every_carried(after)
        .filter(|item| item.is_counted() && item.looks_like(was))
        .find(|item| item.count > claimed(item.id))
        .map(|item| item.id)
}

/// The bottom of the stack `id` is in, if it is in one with others.
fn stack_of(carried: &Inventory, id: Id) -> Option<Id> {
    every_carried(carried)
        .find(|item| !item.above.is_empty() && item.members().any(|one| one.id == id))
        .map(|item| item.id)
}

/// Everything carried in a grid or worn, at any depth, not the bin.
fn every_carried(carried: &Inventory) -> impl Iterator<Item = &Item> {
    fn walk<'a>(item: &'a Item, found: &mut Vec<&'a Item>) {
        found.push(item);
        for placed in &item.contents {
            walk(&placed.item, found);
        }
    }
    let mut found = Vec::new();
    let worn = carried.worn.iter().chain(&carried.bag_slots);
    for item in carried
        .items
        .iter()
        .map(|placed: &Placed| &placed.item)
        .chain(worn)
    {
        walk(item, &mut found);
    }
    found.into_iter()
}
