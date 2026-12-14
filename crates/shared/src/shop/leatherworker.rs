//! What a leatherworker sells: leather goods, slings and lassos, weapons'
//! holders, leather and what tans it, Leatherwork's tools, and snares and
//! tripwires (traps plan PR 10).

use crate::item::ItemKind;

/// The leatherworker's stock, with how much each weighs.
pub(super) const LEATHERWORKER: &[(ItemKind, u64)] = {
    use ItemKind::{
        Alum, Awl, Backpack, Belt, Bolas, Boots, Frog, Gloves, Lasso, Last, Leather, LeatherCord,
        Pouch, Quiver, RoundKnife, Sandals, Scabbard, Sheath, Shoes, ShotPouch, Sling, SlingShot,
        Stamps, Strap, Tanbark, ThrowingNet, Trap, TrapTrigger, Vessel, Whip,
    };
    &[
        (Belt, 2),
        (Boots, 2),
        (Shoes, 2),
        (Sandals, 1),
        (Pouch, 2),
        (Backpack, 1),
        (Gloves, 1),
        (Vessel, 1),
        (Whip, 1),
        (Sling, 1),
        (SlingShot, 1),
        (ShotPouch, 1),
        (Quiver, 1),
        // Weapons' holders hung from the belt (`shared::sheath`).
        (Sheath, 2),
        (Scabbard, 1),
        (Frog, 1),
        (Bolas, 1),
        (Lasso, 1),
        (ThrowingNet, 1),
        (Leather, 2),
        // What goes into a Tannery's Vat with a hide (`shared::tanning`).
        (Tanbark, 2),
        (Alum, 1),
        // Leatherwork's tools and parts (leatherwork plan PR 4): cords
        // and thongs for necklaces (owner), straps.
        (RoundKnife, 1),
        (Awl, 1),
        (Last, 1),
        (Stamps, 1),
        (LeatherCord, 2),
        (Strap, 1),
        // Traps (traps plan PR 10): snares and tripwires, the cord ones
        // (`stock_request` keeps them to Leatherwork's pieces).
        (Trap, 1),
        (TrapTrigger, 1),
    ]
};
