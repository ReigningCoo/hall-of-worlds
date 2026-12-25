use super::*;
use crate::body::Frame;
use crate::creature::{CreatureKind, Size};
use crate::rng::Seed;

/// Rolls of this design, from seeds 0 up.
fn rolled(design: Design, count: u64) -> Vec<ShieldForm> {
    (0..count)
        .map(|seed| {
            let mut rng = Seed::new(seed).rng();
            roll_design(&mut rng, design, Size::Medium, None).expect("every design rolls")
        })
        .collect()
}

#[test]
fn every_design_has_one_row_and_a_name() {
    let all: Vec<Design> = designs().collect();
    for design in &all {
        assert_eq!(all.iter().filter(|other| *other == design).count(), 1);
        assert!(!design.name().is_empty());
        assert_eq!(design.generic().generic(), design.generic(), "{design:?}");
        assert_eq!(design.generic().family(), design.family(), "{design:?}");
    }
}

#[test]
fn every_family_is_a_defence_leaf() {
    for family in Family::ALL {
        assert!(family.skill().is_some(), "{family:?}");
    }
}

#[test]
fn every_design_keeps_inside_its_grid() {
    for (design, outline, (least, most), width) in rolled_designs() {
        let grid = grid_of(outline, design.family())
            .unwrap_or_else(|| panic!("{design:?}: no grid for {outline:?}"));
        assert_eq!(least % STEP_CM, 0, "{design:?}");
        assert_eq!(most % STEP_CM, 0, "{design:?}");
        for height in (least..=most).step_by(usize::from(STEP_CM)) {
            for width in width.at(height) {
                assert!(grid.fits(height, width), "{design:?} {height} × {width}");
            }
        }
    }
}

#[test]
fn rolls_keep_to_the_grids_and_what_their_construction_takes() {
    for family in Family::ALL {
        for seed in 0..300 {
            let mut rng = Seed::new(seed).rng();
            let form = roll_shield(&mut rng, family, Size::Medium, None).unwrap();
            assert_eq!(form.family(), family);
            let grid = grid_of(form.outline(), family).unwrap();
            assert!(grid.fits(form.height, form.width), "{form:?}");
            assert!(form.height <= form.construction.most_cm(), "{form:?}");
            assert!(form.construction.takes(form.main), "{form:?}");
            assert!(
                (form.construction.facings().iter()).any(|&(facing, _)| facing == form.facing),
                "{form:?}"
            );
            assert!(form.grams() > 0);
            assert!(!form.generic_only);
        }
    }
}

#[test]
fn never_made_ones_are_never_rolled() {
    for (design, ..) in rolled_designs() {
        for form in rolled(design, 60) {
            // No all-metal shield over 65 cm.
            if form.construction == Construction::Metal {
                assert!(form.height <= 65, "{form:?}");
            }
            // No boss on kites, heaters or pavises.
            if form.family() == Family::Kite || form.outline() == Outline::Rectangle {
                assert_eq!(form.boss, Boss::None, "{form:?}");
            }
            // The Argive grip only on dished round shields of 80 cm or more.
            if form.grip == Grip::Argive {
                assert!(form.outline() == Outline::Round && form.height >= 80);
                assert_eq!(form.profile, Profile::Dished);
            }
            // No spiked boss on rattan or hide.
            if matches!(
                form.construction,
                Construction::Rattan | Construction::Rawhide | Construction::LayeredHide
            ) {
                assert_ne!(form.boss, Boss::Spiked, "{form:?}");
            }
        }
    }
}

#[test]
fn a_material_asked_for_is_kept_or_refused() {
    for &material in &main_materials() {
        let mut rng = Seed::new(7).rng();
        let form = roll_any_shield(&mut rng, Size::Medium, Some(material))
            .unwrap_or_else(|| panic!("{material:?} is a shield's material"));
        assert_eq!(form.main, material);
    }
    let mut rng = Seed::new(7).rng();
    assert!(
        roll_any_shield(
            &mut rng,
            Size::Medium,
            Some(crate::material::Material::Gold)
        )
        .is_none()
    );
}

#[test]
fn scaled_ones_are_called_by_their_generic_names() {
    let mut rng = Seed::new(3).rng();
    let form = roll_design(&mut rng, Design::Targe, Size::Large, None).unwrap();
    assert_eq!(form.name(), "Round Shield");
    let mut rng = Seed::new(3).rng();
    let form = roll_design(&mut rng, Design::Targe, Size::Medium, None).unwrap();
    assert_eq!(form.name(), "Targe");
}

/// The mean weight of a design's rolls is within 25% of a museum piece's
/// (`docs/context/research-shields.md`, marked `w`).
fn about(design: Design, museum_grams: u32) {
    about_at(design, None, museum_grams);
}

/// As `about`, for those of this height only, when the museum's piece is one
/// size of many.
fn about_at(design: Design, height: Option<u16>, museum_grams: u32) {
    let forms: Vec<ShieldForm> = (rolled(design, 400).into_iter())
        .filter(|form| height.is_none_or(|height| form.height == height))
        .collect();
    let mean = forms
        .iter()
        .map(|form| u64::from(form.grams()))
        .sum::<u64>()
        / forms.len() as u64;
    let museum = u64::from(museum_grams);
    assert!(
        (museum * 75 / 100..=museum * 125 / 100).contains(&mean),
        "{design:?} weighs {mean} g on average, the museum's {museum} g"
    );
}

#[test]
fn weights_match_the_museum_pieces() {
    about(Design::Targe, 2710);
    about(Design::Rotella, 4120);
    about(Design::Dhal, 1560);
    about(Design::Buckler, 1780);
    about(Design::Targhetta, 1310);
    about(Design::Pavise, 6330);
    about(Design::HandPavise, 3410);
    about_at(Design::Adarga, Some(50), 1220);
}

#[test]
#[ignore = "prints every design's weights, for tuning"]
fn print_weights() {
    for (design, ..) in rolled_designs() {
        let forms = rolled(design, 200);
        let grams: Vec<u32> = forms.iter().map(ShieldForm::grams).collect();
        let mean = grams.iter().map(|&g| u64::from(g)).sum::<u64>() / grams.len() as u64;
        let (least, most) = (grams.iter().min().unwrap(), grams.iter().max().unwrap());
        println!("{:<24} {least:>6} {mean:>6} {most:>6}", design.name());
    }
}

#[test]
fn bigger_shields_cover_more_and_ask_more_strength() {
    let frame = Frame::of(CreatureKind::Human).unwrap();
    let buckler = rolled(Design::Buckler, 1)[0];
    let pavise = rolled(Design::Pavise, 1)[0];
    assert!(buckler.cover(Size::Medium, (&frame, Size::Medium)) < 250);
    assert!(pavise.cover(Size::Medium, (&frame, Size::Medium)) > 600);
    assert!(pavise.cover(Size::Medium, (&frame, Size::Medium)) <= MOST_COVER);
    assert!(buckler.strength_asked(Size::Medium) < pavise.strength_asked(Size::Medium));
}

#[test]
fn cells_follow_the_face() {
    let pavise = rolled(Design::Pavise, 1)[0];
    let shape = pavise.shape();
    assert!(shape.height > shape.width, "{shape:?}");
    let buckler = rolled(Design::Buckler, 1)[0];
    assert!(buckler.shape().height <= 2);
}
