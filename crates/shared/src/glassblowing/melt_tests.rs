//! Melting (glass and pottery plan PR 2).

use super::*;
use crate::craft::CERTAIN;
use crate::glass::{Colourant, GlassColour, new_colourant};
use crate::id::{Id, stand_ins};
use crate::item::{Item, ItemKind, Quality};
use crate::material::Material;
use crate::skill::{SkillId, Skills};
use crate::stock::{Stock, StockForm, new_item};

fn counted(kind: ItemKind, count: u32) -> Item {
    let mut item = Item::new(Id::for_test(3), kind);
    item.count = count;
    item
}

fn ingot(material: Material, grams: u32) -> Item {
    let form = StockForm {
        stock: Stock::Ingot,
        material,
        source: None,
        weave: None,
        grams,
        wood: None,
        pattern: None,
        textile: None,
    };
    new_item(form, Quality::Common, Id::for_test(4), None)
}

fn cullet(colour: GlassColour, grams: u32, quality: Quality) -> Item {
    glass_piece(colour, grams, quality, Id::for_test(5), None)
}

fn melt<'a>(sand: u32, flux: Option<&'a Item>, lime: u32) -> Melt<'a> {
    Melt {
        sand,
        flux,
        lime,
        cullet: &[],
        colourant: None,
        furnace: true,
    }
}

#[test]
fn the_flux_sets_the_glass() {
    let ash = counted(ItemKind::Ash, 50);
    let soda = counted(ItemKind::Soda, 2);
    let lead = ingot(Material::Lead, 1000);
    assert_eq!(
        melt(2, Some(&ash), 0).check().unwrap().colour,
        GlassColour::Green
    );
    assert_eq!(
        melt(2, Some(&soda), 2).check().unwrap().colour,
        GlassColour::Clear
    );
    assert_eq!(
        melt(2, Some(&lead), 0).check().unwrap().colour,
        GlassColour::Crystal
    );
    let iron = ingot(Material::Iron, 1000);
    assert_eq!(melt(2, Some(&iron), 0).check(), Err(MeltRefused::NoFlux));
}

#[test]
fn a_melt_takes_what_its_sand_needs_and_gives_most_of_the_batch() {
    let soda = counted(ItemKind::Soda, 5);
    let checked = melt(2, Some(&soda), 2).check().unwrap();
    assert_eq!((checked.flux, checked.lime, checked.steps), (2, 2, 0));
    // 2 kg sand, 1 kg soda, 500 g lime: 3.5 kg, 80% of it glass.
    assert_eq!(checked.grams, 2800);
    let short = counted(ItemKind::Soda, 1);
    assert_eq!(
        melt(2, Some(&short), 2).check(),
        Err(MeltRefused::TooLittleFlux)
    );
}

#[test]
fn soda_glass_without_lime_weeps() {
    let soda = counted(ItemKind::Soda, 1);
    assert_eq!(
        melt(1, Some(&soda), 0).check().unwrap().steps,
        NO_LIME_STEPS
    );
    let ash = counted(ItemKind::Ash, ASH_PER_SAND);
    assert_eq!(
        melt(1, Some(&ash), 0).check().unwrap().steps,
        0,
        "ash has its own"
    );
}

#[test]
fn melts_need_a_furnace_and_something_to_melt() {
    let soda = counted(ItemKind::Soda, 1);
    let cold = Melt {
        furnace: false,
        ..melt(1, Some(&soda), 1)
    };
    assert_eq!(cold.check(), Err(MeltRefused::NoFurnace));
    assert_eq!(melt(0, None, 0).check(), Err(MeltRefused::Empty));
    assert_eq!(melt(1, None, 0).check(), Err(MeltRefused::NoFlux));
}

#[test]
fn cullet_remelts_alone_in_its_own_colour() {
    let blue = cullet(GlassColour::Blue, 2000, Quality::Uncommon);
    let pieces = [&blue];
    let alone = Melt {
        cullet: &pieces,
        ..melt(0, None, 0)
    };
    let checked = alone.check().unwrap();
    assert_eq!((checked.colour, checked.grams), (GlassColour::Blue, 1900));
    let green = cullet(GlassColour::Green, 500, Quality::Common);
    let mixed = [&blue, &green];
    let mixed = Melt {
        cullet: &mixed,
        ..melt(0, None, 0)
    };
    assert_eq!(mixed.check(), Err(MeltRefused::WrongCullet));
}

#[test]
fn cullet_of_another_colour_muddies_a_batch() {
    let soda = counted(ItemKind::Soda, 1);
    let green = cullet(GlassColour::Green, 500, Quality::Common);
    let pieces = [&green];
    let checked = Melt {
        cullet: &pieces,
        ..melt(1, Some(&soda), 1)
    };
    assert_eq!(checked.check().unwrap().steps, OFF_COLOUR_STEPS);
}

#[test]
fn colourants_colour_a_kilogram_each_and_manganese_clears_in_less() {
    let soda = counted(ItemKind::Soda, 2);
    let cobalt = new_colourant(Colourant::Cobalt, 2, Id::for_test(6), None);
    let blue = Melt {
        colourant: Some(&cobalt),
        ..melt(2, Some(&soda), 2)
    };
    let checked = blue.check().unwrap();
    assert_eq!((checked.colour, checked.colourant), (GlassColour::Blue, 2));
    let one = new_colourant(Colourant::Cobalt, 1, Id::for_test(6), None);
    let faint = Melt {
        colourant: Some(&one),
        ..melt(2, Some(&soda), 2)
    };
    assert_eq!(faint.check(), Err(MeltRefused::TooLittleColourant));
    let ash = counted(ItemKind::Ash, 2 * ASH_PER_SAND);
    let manganese = new_colourant(Colourant::Manganese, 1, Id::for_test(6), None);
    let cleared = Melt {
        colourant: Some(&manganese),
        ..melt(2, Some(&ash), 0)
    };
    assert_eq!(cleared.check().unwrap().colour, GlassColour::Clear);
}

#[test]
fn gold_strikes_ruby_only_in_lead_glass() {
    let gold = ingot(Material::Gold, 10);
    let lead = ingot(Material::Lead, LEAD_PER_SAND);
    let ruby = Melt {
        colourant: Some(&gold),
        ..melt(1, Some(&lead), 0)
    };
    assert_eq!(ruby.check().unwrap().colour, GlassColour::Ruby);
    let soda = counted(ItemKind::Soda, 1);
    let wrong = Melt {
        colourant: Some(&gold),
        ..melt(1, Some(&soda), 1)
    };
    assert_eq!(wrong.check(), Err(MeltRefused::RubyNeedsLead));
}

#[test]
fn harder_colours_halve_the_chance_and_quality_follows_the_cullet() {
    let soda = counted(ItemKind::Soda, 1);
    let poor = cullet(GlassColour::Clear, 500, Quality::Poor);
    let pieces = [&poor];
    let clear = Melt {
        cullet: &pieces,
        ..melt(1, Some(&soda), 1)
    };
    let mut skills = Skills::default();
    skills.set_percent(SkillId::find(GLASSBLOWING).unwrap(), 100);
    let checked = clear.check().unwrap();
    let planned = plan_melt(&clear, &checked, Some(Quality::Common), &skills);
    assert!(planned.chance >= CERTAIN);
    assert_eq!(planned.quality, Quality::Poor);
    let lead = ingot(Material::Lead, LEAD_PER_SAND);
    let crystal = melt(1, Some(&lead), 0);
    let checked = crystal.check().unwrap();
    let unskilled = Skills::default();
    let planned = plan_melt(&crystal, &checked, Some(Quality::Common), &unskilled);
    assert!(planned.chance < CERTAIN);
    assert_eq!(colour_halvings(GlassColour::Ruby), 2);
}

#[test]
fn a_big_melt_comes_out_in_pieces_of_glass() {
    let checked = MeltChecked {
        colour: GlassColour::Amber,
        grams: 23_000,
        flux: 0,
        lime: 0,
        colourant: 0,
        steps: 0,
    };
    let mut ids = stand_ins();
    let pieces = melted(&checked, Quality::Uncommon, None, &mut ids);
    let grams: Vec<u32> = pieces.iter().map(|it| it.stock().unwrap().grams).collect();
    assert_eq!(grams, [10_000, 10_000, 3000]);
    let stock = pieces[0].stock().unwrap();
    assert_eq!(stock.glass_colour(), Some(GlassColour::Amber));
    assert_eq!(pieces[0].quality, Some(Quality::Uncommon));
}
