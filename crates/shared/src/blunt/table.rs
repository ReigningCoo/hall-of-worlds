//! The named blunt weapons, from the research recorded in
//! `docs/context/research-blunt-weapons.md`. A generic row is only there to
//! roll from: such a weapon takes the generic name of its cell. A specific
//! row's name goes on anything of its family that fits it, however it was
//! rolled.

mod chains;
mod clubs;
mod fists;
mod flails;
mod hammers;
mod maces;
mod staves;
mod sticks;
mod templates;
mod whips;

use super::{
    Back, BluntForm, Build, CELLS, Face, Family, Fitting, Head, Hidden, Join, Section, Span, Taper,
    Top, overlap, within,
};
use crate::blade::Hands;
use crate::material::Material;

/// What a name asks for. An empty list means anything will do, except where
/// `properties` says a part doesn't apply to the build.
#[derive(Clone, Copy, Debug)]
pub(super) struct Row {
    pub name: &'static str,
    pub family: Family,
    pub generic: bool,
    /// How often this is rolled in its family, from how well known the name is.
    pub weight: u64,
    /// A work tool, a weapon until it is a real tool too.
    pub tool: bool,
    pub build: Build,
    pub head: Span,
    pub handle: Span,
    /// The head's cross-section in mm², by which its weight goes.
    pub girth: Span,
    /// The haft's (or cord's) thickness in mm.
    pub thickness: Span,
    /// Never empty: what the head may be.
    pub heads: &'static [Head],
    pub face: &'static [Face],
    pub flanges: &'static [u8],
    pub spikes: &'static [bool],
    pub top: &'static [Top],
    pub back: &'static [Back],
    pub section: &'static [Section],
    pub taper: &'static [Taper],
    pub join: &'static [Join],
    pub sections: &'static [u8],
    pub tails: &'static [u8],
    pub hands: &'static [Hands],
    /// Each there or not, by chance.
    pub fittings: &'static [Fitting],
    /// Always there; a name asks for these.
    pub must: &'static [Fitting],
    /// Empty: nothing hidden.
    pub hidden: &'static [Hidden],
    /// What the head is made of, by how often; empty: the haft's. A name asks
    /// for one of these (or the haft's).
    pub head_materials: &'static [(Material, u64)],
    pub haft_materials: &'static [(Material, u64)],
}

impl Row {
    /// Every part of the size grid this row's lengths reach.
    pub fn places(&self) -> impl Iterator<Item = (Span, Span)> + '_ {
        let cells = CELLS.iter().filter(|cell| cell.build == self.build);
        cells.filter_map(|cell| {
            let head = overlap(self.head, cell.head)?;
            let handle = overlap(self.handle, cell.handle)?;
            Some((head, handle))
        })
    }

    pub fn fits(&self, form: &BluntForm) -> bool {
        fn open<T: PartialEq>(allowed: &[T], value: T) -> bool {
            allowed.is_empty() || allowed.contains(&value)
        }
        let hidden = match self.hidden {
            [] => form.hidden == Hidden::None,
            allowed => allowed.contains(&form.hidden),
        };
        self.family == form.family
            && self.build == form.build
            && within(self.head, form.head)
            && within(self.handle, form.handle)
            && self.heads.contains(&form.head_kind)
            && open(self.face, form.face)
            && open(self.flanges, form.flanges)
            && open(self.spikes, form.spikes)
            && open(self.top, form.top)
            && open(self.back, form.back)
            && open(self.section, form.section)
            && open(self.taper, form.taper)
            && open(self.join, form.join)
            && open(self.sections, form.sections)
            && open(self.tails, form.tails)
            && open(self.hands, form.hands)
            && self.must.iter().all(|&fitting| form.fittings.has(fitting))
            && hidden
            && self
                .heads_of()
                .iter()
                .any(|&(material, _)| alike(material, form.head_material))
    }

    /// What its head may be made of: the haft's materials for one piece.
    pub fn heads_of(&self) -> &'static [(Material, u64)] {
        match self.head_materials {
            [] => self.haft_materials,
            listed => listed,
        }
    }

    /// How many things this asks for, so the name asking for the most wins.
    pub fn specifics(&self) -> usize {
        let lists = [
            self.face.len(),
            self.flanges.len(),
            self.spikes.len(),
            self.top.len(),
            self.back.len(),
            self.section.len(),
            self.taper.len(),
            self.join.len(),
            self.sections.len(),
            self.tails.len(),
            self.hands.len(),
            self.must.len(),
            self.hidden.len(),
        ];
        lists.iter().filter(|allowed| **allowed > 0).count()
    }
}

/// Every row, family by family, in the order they are rolled from: best known
/// first within each family. Changing the order changes rolls.
pub(super) fn rows() -> impl Iterator<Item = &'static Row> {
    [
        clubs::CLUBS,
        maces::MACES,
        hammers::HAMMERS,
        flails::FLAILS,
        chains::CHAINS,
        staves::STAVES,
        sticks::STICKS,
        whips::WHIPS,
        fists::FISTS,
    ]
    .into_iter()
    .flatten()
}

/// Whether a head of `made` answers to a row's `listed` material: the same,
/// or any wood for a wooden one (Woodwork makes them of every wood: woodwork
/// plan PR 8).
fn alike(listed: Material, made: Material) -> bool {
    use crate::material::Category::Wood;
    listed == made || (listed.category() == Wood && made.category() == Wood)
}
