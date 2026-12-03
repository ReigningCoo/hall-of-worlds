//! `BluntForm::in_wood` and `is_all_wood`: a blunt weapon wholly of one wood,
//! as Woodwork makes it (woodwork plan PR 8): its metal parts (spikes, studs,
//! fittings, hidden parts, a chain) left off or made of what a woodworker
//! has, its wooden parts all of that wood.

use super::{Back, BluntForm, Decoration, Fittings, Head, Hidden, Join, Top};
use crate::material::{Category, Material};

impl BluntForm {
    /// This weapon made wholly of `wood`: what would be metal is left off
    /// (spikes, a top spike, anything behind the head, fittings, hidden
    /// parts, tacks, inlay and engraving carved instead, tassels), studs and
    /// flanges, or a sap's bag, become a plain head, a chain a thong (Claude's first guess).
    /// Its name follows from what is left, so a row asking for a fitting
    /// loses it.
    pub fn in_wood(&mut self, wood: Material) {
        self.head_kind = match self.head_kind {
            Head::Studded | Head::Sap => Head::Thickened,
            Head::SpikedBall | Head::Flanged => Head::Knob,
            other => other,
        };
        self.flanges = 0;
        self.spikes = false;
        self.top = Top::None;
        self.back = Back::None;
        self.fittings = Fittings::NONE;
        self.hidden = Hidden::None;
        if matches!(self.join, Join::Chain | Join::Rings) {
            self.join = Join::Thong;
        }
        self.decoration = match self.decoration {
            Decoration::Tacks | Decoration::Inlaid | Decoration::Engraved => Decoration::Carved,
            Decoration::Tasselled => Decoration::Plain,
            other => other,
        };
        self.head_material = wood;
        self.haft_material = wood;
    }

    /// Whether it is wholly of wood, but for a thong or rope joining it.
    pub fn is_all_wood(&self) -> bool {
        let wood = |material: Material| material.category() == Category::Wood;
        wood(self.head_material)
            && wood(self.haft_material)
            && !self.spikes
            && self.flanges == 0
            && self.top == Top::None
            && self.back == Back::None
            && self.fittings == Fittings::NONE
            && self.hidden == Hidden::None
            && !matches!(self.join, Join::Chain | Join::Rings)
            && !matches!(
                self.head_kind,
                Head::Studded | Head::SpikedBall | Head::Flanged | Head::Sap
            )
            && !matches!(
                self.decoration,
                Decoration::Tacks | Decoration::Inlaid | Decoration::Engraved
            )
    }
}
