//! `GarmentOpt`: a garment's own options by name (tailoring plan PR 3b,
//! owner 2026-12-04), shared by clothes and underclothes, and which tool
//! decides each: the Shears the garment and its cut, the Needle what is
//! sewn on (closures, decoration, lining, stays, quilting, fur, gold thread).

use serde::{Deserialize, Serialize};

/// One of a garment's own options. A name may mean a different list for
/// each garment (a tunic's decoration isn't a robe's): it is asked of one
/// garment at a time.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum GarmentOpt {
    // Cut (the Shears').
    Form,
    Width,
    End,
    Length,
    Neck,
    Sleeves,
    Shape,
    Make,
    EarFlaps,
    Brim,
    Top,
    Collar,
    Fingers,
    Cuff,
    Crown,
    Reach,
    FaceCovered,
    Turban,
    Veil,
    Lappets,
    Chaperon,
    Cape,
    Tail,
    Face,
    Front,
    Waist,
    Fullness,
    Ends,
    LegWraps,
    Fit,
    Feet,
    Height,
    Colours,
    Cut,
    Toe,
    // Sewn on (the Needle's).
    Fittings,
    Fastening,
    Pleated,
    Lacing,
    Stiffening,
    Padding,
    Decoration,
    FurLined,
    ChinStrap,
    Lace,
    Edge,
    Ruff,
    Lining,
    Closure,
    Stays,
    Held,
    // New options go at the end: messages carry one by its place in this list.
}

impl GarmentOpt {
    /// Whether the Needle decides it; else the Shears do.
    pub fn sewn(self) -> bool {
        use GarmentOpt::*;
        matches!(
            self,
            Fittings
                | Fastening
                | Pleated
                | Lacing
                | Stiffening
                | Padding
                | Decoration
                | FurLined
                | ChinStrap
                | Lace
                | Edge
                | Ruff
                | Lining
                | Closure
                | Stays
                | Held
        )
    }
}
