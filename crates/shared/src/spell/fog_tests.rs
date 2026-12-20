//! The Fog spell (fog plan PR 4): Water and Air make a harmless fog, thinner
//! than steam but lasting longer and thicker by its count, that hides what is
//! behind two cells of it and muffles sound.

use super::*;
use crate::dungeon::{Cell, Level, line_is_clear};
use crate::fog::{OPAQUE, STEAM};
use crate::lang::{Lang, Language};
use crate::noise::muffled;
use crate::spot::Spot;

fn fog() -> Outcome {
    Outcome::Mixture(Mixture::Fog)
}

fn open_row() -> Level {
    let mut level = Level::new(0, 0, 9, 1);
    for x in 0..9 {
        level.set(x, 0, Cell::Floor);
    }
    level
}

#[test]
fn water_and_air_make_fog() {
    let step = EffectStep {
        effects: vec![(Effect::Water, 2), (Effect::Air, 1)],
    };
    let water = Outcome::Part(Part::plain(Effect::Water));
    assert_eq!(outcomes(&step), [(fog(), 1), (water, 1)]);
    // Fire, Water and Air: steam comes first, the Air left over.
    let step = EffectStep {
        effects: vec![(Effect::Fire, 1), (Effect::Water, 1), (Effect::Air, 1)],
    };
    let air = Outcome::Part(Part::plain(Effect::Air));
    assert_eq!(
        outcomes(&step),
        [(Outcome::Mixture(Mixture::Steam), 1), (air, 1)]
    );
}

#[test]
fn fog_does_no_harm_and_leaves_a_cloud() {
    let does = acts(fog());
    assert_eq!(does.clouds, Some(Cloud::Fog));
    assert!(!does.harms && !does.douses && does.on_place());
    assert_eq!(
        harm_before_resisting(fog(), 3, None),
        crate::vitals::Points::ZERO
    );
    assert_eq!(fog().aim(), Aim::Neutral);
}

#[test]
fn fog_is_thinner_than_steam_longer_and_thicker_by_its_count() {
    assert_eq!(Cloud::Fog.density(1), FOG_DENSITY);
    assert_eq!(Cloud::Fog.density(2), FOG_DENSITY + FOG_DENSITY_EACH);
    assert_eq!(Cloud::Fog.density(99), FOG_DENSITY_MOST);
    const { assert!(FOG_DENSITY_MOST < STEAM) };
    assert_eq!(Cloud::Steam.density(1), STEAM);
    assert!(Cloud::Fog.seconds() > Cloud::Steam.seconds());
}

#[test]
fn one_cell_of_fog_thins_sight_and_two_hide() {
    let mut level = open_row();
    level.set_spell_fog(3, 0, Cloud::Fog.density(1));
    assert!(line_is_clear(&level, (0, 0), (6, 0)), "one cell thins");
    level.set_spell_fog(4, 0, Cloud::Fog.density(1));
    assert!(u32::from(Cloud::Fog.density(1)) * 2 >= OPAQUE);
    assert!(!line_is_clear(&level, (0, 0), (6, 0)), "two cells hide");
}

#[test]
fn fog_muffles_sound() {
    let mut level = open_row();
    let (from, to) = (Spot::middle_of((0, 0)), Spot::middle_of((6, 0)));
    let clear = muffled(&level, from, to, 1000);
    for x in 2..5 {
        level.set_spell_fog(x, 0, Cloud::Fog.density(2));
    }
    assert!(muffled(&level, from, to, 1000) < clear / 2);
}

#[test]
fn fog_is_named_and_told() {
    let lang = Lang::new(Language::English);
    let spell = Spell::new(vec![
        Step::at(Where::Point, 1),
        Step::effects(&[(Effect::Water, 1), (Effect::Air, 1)]),
    ]);
    let lines = tip_lines(&spell, None, &lang);
    assert!(
        lines
            .iter()
            .any(|line| line.text.contains("fog hiding sight") && line.text.contains("20 s")),
        "{lines:?}"
    );
    assert!(
        !lines.iter().any(|line| line.text.contains("harm")),
        "{lines:?}"
    );
}
