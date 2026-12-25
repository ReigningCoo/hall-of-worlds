//! Dirty Water in Alchemy (procedural liquids plan PR 3, owner, 2026-12-09):
//! plain water to the doses, but Poor at best, luck or no luck; filtered on
//! its own it comes out as Water.

use super::*;
use crate::brewing::BrewSkills;
use crate::herb::Stat;
use crate::item::Quality;
use crate::potion::{Contents, Dose, Liquid, Water};

/// Skilled enough (a quarter) for 24 steps of a stat.
fn brewer() -> AlchemySkills {
    AlchemySkills {
        brew: BrewSkills {
            alchemy: 2500,
            herbalism: 0,
        },
        ..AlchemySkills::default()
    }
}

fn run(source: Option<Stored>, steps: Vec<Step<'_>>) -> Result<Planned, Refused> {
    let process = Process {
        source,
        steps,
        at_bench: false,
    };
    plan(&process, brewer())
}

/// A Powder making a Common potion from one unit of water.
fn strong_powder() -> Option<Stored> {
    let doses = [(Stat::Aura, 12)];
    let contents = Contents::new(doses.iter().map(|&(stat, step)| Dose { stat, step }));
    Some(Stored {
        form: Form::Powder,
        contents,
    })
}

fn retort(waters: &[Water]) -> Step<'static> {
    Step::Retort {
        liquids: waters.iter().map(|&w| Liquid::Water(w)).collect(),
        solid: None,
    }
}

#[test]
fn dirty_water_brews_as_plain_water_but_poor() {
    let clean = run(strong_powder(), vec![retort(&[Water::Plain])]).unwrap();
    let dirty = run(strong_powder(), vec![retort(&[Water::Dirty])]).unwrap();
    assert_eq!(clean.product, dirty.product, "the same doses");
    assert!(clean.quality > Some(Quality::Poor), "{:?}", clean.quality);
    assert_eq!(dirty.quality, Some(Quality::Poor));
    assert!(dirty.dirty && !clean.dirty);
}

#[test]
fn luck_never_lifts_dirty_water_past_poor() {
    let dirty = run(strong_powder(), vec![retort(&[Water::Plain, Water::Dirty])]).unwrap();
    // A roll of 0 is the luckiest there is (two steps).
    let Outcome::Made { quality, .. } = outcome(&dirty, 0, 0) else {
        panic!("a certain chance");
    };
    assert_eq!(quality, Some(Quality::Poor));
    let clean = run(strong_powder(), vec![retort(&[Water::Plain])]).unwrap();
    let Outcome::Made { quality, .. } = outcome(&clean, 0, 0) else {
        panic!("a certain chance");
    };
    assert!(quality > clean.quality, "luck lifts clean work");
}

#[test]
fn the_cap_survives_a_cupel() {
    let steps = vec![retort(&[Water::Dirty]), Step::Cupel];
    let planned = run(strong_powder(), steps).unwrap();
    assert_eq!(planned.quality, Some(Quality::Poor));
}

#[test]
fn dirty_water_alone_filtered_is_water() {
    let dirty = [Water::Dirty; 3];
    let filter = Step::Filter { powder: None };
    let planned = run(None, vec![retort(&dirty), filter]).unwrap();
    assert_eq!(planned.product, Product::Water { bottles: 3 });
    assert_eq!(planned.quality, None);
    assert!(!planned.dirty);
}

#[test]
fn a_filter_with_no_powder_still_wants_only_dirty_water() {
    let filter = || Step::Filter { powder: None };
    let mixed = run(None, vec![retort(&[Water::Dirty, Water::Plain]), filter()]);
    assert_eq!(mixed.unwrap_err(), Refused::NoPowder);
    let plain = run(None, vec![retort(&[Water::Plain]), filter()]);
    assert_eq!(plain.unwrap_err(), Refused::NoPowder);
    let potion = run(strong_powder(), vec![retort(&[Water::Dirty]), filter()]);
    assert_eq!(potion.unwrap_err(), Refused::NoPowder);
}

#[test]
fn dirty_water_leaches_no_alum() {
    let leach = |water| Step::Retort {
        liquids: vec![Liquid::Water(water)],
        solid: Some(Solid::AlumStone),
    };
    assert!(run(None, vec![leach(Water::Plain)]).is_ok());
    assert_eq!(
        run(None, vec![leach(Water::Dirty)]).unwrap_err(),
        Refused::NoLiquid
    );
}
