//! A site's levels, each generated the first time it is asked for and then
//! handed out again. Going into a castle looks at its few levels dozens of
//! times (both ends of every staircase, on every floor), and each is slow to
//! make.

use std::cell::OnceCell;

use super::{Site, SiteLevel};

/// The levels of `site`, for as long as someone is being put into it. They
/// are as generated: to change one, clone it first.
///
/// A `OnceCell` is a slot that can be filled once, even through a shared
/// reference, so everything can read from one `&MadeLevels`.
pub struct MadeLevels<'a> {
    site: &'a Site,
    made: Vec<OnceCell<SiteLevel>>,
}

impl<'a> MadeLevels<'a> {
    /// `site`'s levels, none made yet.
    pub fn new(site: &'a Site) -> Self {
        let made = (0..site.levels()).map(|_| OnceCell::new()).collect();
        Self { site, made }
    }

    /// The site they are of.
    pub fn site(&self) -> &'a Site {
        self.site
    }

    /// Level `index` as `Site::level` generates it.
    pub fn level(&self, index: u32) -> &SiteLevel {
        self.made[index as usize].get_or_init(|| self.site.level(index))
    }
}

#[cfg(test)]
mod tests;
