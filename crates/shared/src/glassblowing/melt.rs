//! Melting (owner): the Glass Pot takes Sand, a flux, Lime, cullet (any
//! glass stock, remelted) and a colourant, and gives Glass stock by grams
//! and colour. Only at a lit Glass Furnace (or a town's); one step. Ruby's
//! colour is gold struck in lead glass: a Gold ingot in the colourant's box.

use super::Flux;
use crate::glass::{Colourant, GlassColour, LIME_GRAMS, SAND_GRAMS};
use crate::item::Item;
use crate::material::Material;
use crate::stock::Stock;

/// Grams of a Gold ingot for each kilogram of a ruby melt.
pub const GOLD_PER_KG: u32 = 1;

/// What a melt is given, box by box.
#[derive(Clone, Copy, Debug)]
pub struct Melt<'a> {
    /// Sand items (each `SAND_GRAMS`).
    pub sand: u32,
    /// The flux's box: Ash, Soda or a Lead ingot.
    pub flux: Option<&'a Item>,
    /// Lime items (each `LIME_GRAMS`).
    pub lime: u32,
    /// Pieces of glass stock to remelt.
    pub cullet: &'a [&'a Item],
    /// The colourant's box: a Colourant stack, or a Gold ingot for ruby.
    pub colourant: Option<&'a Item>,
    /// At a lit Glass Furnace, or a town's.
    pub furnace: bool,
}

/// Why a melt can't go ahead.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MeltRefused {
    /// Nothing hot is done away from a lit Glass Furnace (owner).
    NoFurnace,
    /// Neither sand nor cullet.
    Empty,
    /// Sand with no flux, or something in the flux's box that isn't one.
    NoFlux,
    /// A flux with no sand to melt.
    FluxWithoutSand,
    /// Less flux than the sand takes (`Flux::needed`).
    TooLittleFlux,
    /// A cullet box holding something other than glass, or cullet of
    /// several colours melted alone.
    WrongCullet,
    /// The colourant's box holds something else.
    WrongColourant,
    /// Less colourant than the melt takes (a Colourant a kilogram; Gold
    /// `GOLD_PER_KG`); Manganese under its dose clears instead.
    TooLittleColourant,
    /// Gold strikes ruby only in lead glass.
    RubyNeedsLead,
}

/// What a checked melt takes and gives.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MeltChecked {
    pub colour: GlassColour,
    /// Glass it gives, in grams (`MELT_YIELD_PERCENT` of the batch, all the
    /// cullet less `CULLET_LOSS_PERCENT`).
    pub grams: u32,
    /// The flux taken: pieces of Ash or Soda, or grams of Lead.
    pub flux: u32,
    /// Lime items taken (as many as the sand, if there are).
    pub lime: u32,
    /// Colourant taken: pieces, or grams of Gold.
    pub colourant: u32,
    /// Quality steps from the batch: soda glass without lime, cullet of
    /// another colour.
    pub steps: i32,
}

/// The batch's share that becomes glass, in percent (gases boil off).
pub const MELT_YIELD_PERCENT: u32 = 80;
/// Cullet lost in remelting, in percent.
pub const CULLET_LOSS_PERCENT: u32 = 5;
/// Quality steps for soda glass melted without enough lime (it weeps).
pub const NO_LIME_STEPS: i32 = -1;
/// Quality steps for cullet of another colour in the melt.
pub const OFF_COLOUR_STEPS: i32 = -1;

/// Cullet's colour: glass stock of a known colour.
fn cullet_colour(item: &Item) -> Option<GlassColour> {
    item.stock()
        .filter(|stock| stock.stock == Stock::Glass)
        .and_then(|stock| stock.glass_colour())
}

/// A Gold ingot's grams.
fn gold_grams(item: &Item) -> Option<u32> {
    item.stock()
        .filter(|stock| stock.stock == Stock::Ingot && stock.material == Material::Gold)
        .map(|stock| stock.grams)
}

impl Melt<'_> {
    /// The cullet's grams.
    fn cullet_grams(&self) -> u32 {
        (self.cullet.iter())
            .map(|item| item.stock().map_or(0, |stock| stock.grams))
            .sum()
    }

    /// Kilograms of the melt the colourant must colour, rounded up.
    fn kilograms(&self) -> u32 {
        (self.sand + self.cullet_grams().div_ceil(1000)).max(1)
    }

    /// Checks it: its colour, what it takes and gives.
    pub fn check(&self) -> Result<MeltChecked, MeltRefused> {
        if !self.furnace {
            return Err(MeltRefused::NoFurnace);
        }
        if self.sand == 0 && self.cullet.is_empty() {
            return Err(MeltRefused::Empty);
        }
        let colours: Vec<GlassColour> = (self.cullet.iter())
            .map(|item| cullet_colour(item).ok_or(MeltRefused::WrongCullet))
            .collect::<Result<_, _>>()?;
        let (base, flux, flux_taken) = self.flux()?;
        let base = match base {
            Some(colour) => colour,
            None if colours.iter().all(|&colour| colour == colours[0]) => colours[0],
            None => return Err(MeltRefused::WrongCullet),
        };
        let (colour, colourant, colourant_grams) = self.coloured(base)?;
        let mut steps = 0;
        let lime = match flux.filter(|flux| flux.wants_lime()) {
            Some(_) if self.lime < self.sand => {
                steps += NO_LIME_STEPS;
                self.lime
            }
            Some(_) => self.sand,
            None => self.lime.min(self.sand),
        };
        if colours.iter().any(|&cullet| cullet != colour) {
            steps += OFF_COLOUR_STEPS;
        }
        let flux_grams = flux.map_or(0, |flux| flux.grams(flux_taken));
        let batch = self.sand * SAND_GRAMS + flux_grams + lime * LIME_GRAMS + colourant_grams;
        let cullet = self.cullet_grams();
        let grams = batch * MELT_YIELD_PERCENT / 100 + cullet * (100 - CULLET_LOSS_PERCENT) / 100;
        Ok(MeltChecked {
            colour,
            grams,
            flux: flux_taken,
            lime,
            colourant,
            steps,
        })
    }

    /// The flux's colour (none for cullet alone), the flux and how much of
    /// it is taken.
    fn flux(&self) -> Result<(Option<GlassColour>, Option<Flux>, u32), MeltRefused> {
        let flux = match self.flux {
            None => None,
            Some(item) => Some((Flux::of(item).ok_or(MeltRefused::NoFlux)?, item)),
        };
        match (self.sand, flux) {
            (0, None) => Ok((None, None, 0)),
            (0, Some(_)) => Err(MeltRefused::FluxWithoutSand),
            (_, None) => Err(MeltRefused::NoFlux),
            (sand, Some((flux, item))) => {
                let needed = flux.needed(sand);
                match flux.amount(item) < needed {
                    true => Err(MeltRefused::TooLittleFlux),
                    false => Ok((Some(flux.colour()), Some(flux), needed)),
                }
            }
        }
    }

    /// The colour the colourant gives `base`, how much of it is taken
    /// (pieces, or grams of gold) and what that weighs.
    fn coloured(&self, base: GlassColour) -> Result<(GlassColour, u32, u32), MeltRefused> {
        let Some(item) = self.colourant else {
            return Ok((base, 0, 0));
        };
        let kilograms = self.kilograms();
        if let Some(gold) = gold_grams(item) {
            if base != GlassColour::Crystal {
                return Err(MeltRefused::RubyNeedsLead);
            }
            let needed = kilograms * GOLD_PER_KG;
            return match gold < needed {
                true => Err(MeltRefused::TooLittleColourant),
                false => Ok((GlassColour::Ruby, needed, needed)),
            };
        }
        let colourant = (item.colourant())
            .map(|form| form.colourant)
            .ok_or(MeltRefused::WrongColourant)?;
        let pieces = item.count;
        let weight = |pieces: u32| pieces * colourant.grams();
        match colourant {
            _ if pieces >= kilograms => Ok((colourant.glass(), kilograms, weight(kilograms))),
            // A little manganese, glassmakers' soap, clears green glass.
            Colourant::Manganese if pieces > 0 && base == GlassColour::Green => {
                Ok((GlassColour::Clear, pieces, weight(pieces)))
            }
            _ => Err(MeltRefused::TooLittleColourant),
        }
    }
}
