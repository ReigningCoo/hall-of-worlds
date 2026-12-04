//! What a ring or necklace can be asked to be (`choices`): its metal,
//! settings and gems, and its own options (jewellery plan PR 2), each value
//! one its ask's check passes with the rest of the request.

use super::Cut;
use super::choices::{Choices, passing};
use super::gem::GemAsk;
use super::necklace::{Link, NecklaceLength, OrnamentKind, StrandKind, Thickness, TorcEnd};
use super::necklace_ask::{NecklaceAsk, SETTINGS as NECKLACE_SETTINGS, necklace_metals};
use super::request::RollRequest;
use super::ring::{BandWidth, Pattern, Profile};
use super::ring_ask::RingAsk;
use crate::item::Quality;
use crate::material::Material;

/// The settings a ring may have.
const SETTINGS: [u8; 5] = [0, 1, 2, 3, 5];

pub(super) fn ring_choices(quality: Quality, request: &RollRequest) -> Choices {
    let ask = RingAsk::of(request);
    let ok = |ask: RingAsk| ask.check(quality).is_ok();
    let gem = ask.gem;
    Choices {
        materials: passing(necklace_metals(), |metal| {
            ok(RingAsk {
                metal: Some(metal),
                ..ask
            })
        }),
        settings: passing(SETTINGS, |count| {
            ok(RingAsk {
                settings: Some(count),
                ..ask
            })
        }),
        gem_materials: passing(Material::GEMS, |material| {
            let gem = GemAsk {
                material: Some(material),
                ..gem
            };
            ok(RingAsk { gem, ..ask })
        }),
        gem_cuts: passing(Cut::ALL, |cut| {
            let gem = GemAsk {
                cut: Some(cut),
                ..gem
            };
            ok(RingAsk { gem, ..ask })
        }),
        profiles: passing(Profile::ALL, |profile| {
            ok(RingAsk {
                profile: Some(profile),
                ..ask
            })
        }),
        band_widths: passing(BandWidth::ALL, |width| {
            ok(RingAsk {
                width: Some(width),
                ..ask
            })
        }),
        surfaces: passing(Pattern::ALL, |surface| {
            ok(RingAsk {
                surface: Some(surface),
                ..ask
            })
        }),
        ..Choices::default()
    }
}

pub(super) fn necklace_choices(quality: Quality, request: &RollRequest) -> Choices {
    let ask = NecklaceAsk::of(request);
    let ok = |ask: NecklaceAsk| ask.check(quality).is_ok();
    let gem = ask.gem;
    let with = |change: &dyn Fn(&mut NecklaceAsk)| {
        let mut asked = ask;
        change(&mut asked);
        ok(asked)
    };
    Choices {
        materials: passing(necklace_metals(), |metal| with(&|a| a.metal = Some(metal))),
        settings: passing(NECKLACE_SETTINGS, |count| {
            with(&|a| a.settings = Some(count))
        }),
        gem_materials: passing(Material::GEMS, |material| {
            let gem = GemAsk {
                material: Some(material),
                ..gem
            };
            with(&|a| a.gem = gem)
        }),
        gem_cuts: passing(Cut::ALL, |cut| {
            let gem = GemAsk {
                cut: Some(cut),
                ..gem
            };
            with(&|a| a.gem = gem)
        }),
        strands: passing(StrandKind::ALL, |v| with(&|a| a.strand = Some(v))),
        ornaments: passing(OrnamentKind::ALL, |v| with(&|a| a.ornament = Some(v))),
        lengths: passing(NecklaceLength::ALL, |v| with(&|a| a.length = Some(v))),
        thicknesses: passing(Thickness::ALL, |v| with(&|a| a.thickness = Some(v))),
        chain_links: passing(Link::ALL, |v| with(&|a| a.link = Some(v))),
        torc_ends: passing(TorcEnd::ALL, |v| with(&|a| a.ends = Some(v))),
        ..Choices::default()
    }
}
