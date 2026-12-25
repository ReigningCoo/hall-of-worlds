//! The Fog spell (fog plan PR 4): Water and Air cast on oneself leave fog
//! round the caster, on the players' level and the mobs' copy alike, told to
//! the level; steam over Fog shows while it lasts, then the Fog again.

use shared::fog::STEAM;
use shared::protocol::{ServerMessage, SpellNews};
use shared::skill::practice_for;
use shared::spell::{Cloud, Effect, FOG_SECONDS};

use super::{cast, magician, on_self};
use crate::connections::tests::TestClient;

/// The spell fog on `cell` as the player's level and its mobs' copy have it.
fn fog_at(test: &TestClient, (x, y): (i64, i64)) -> (u8, u8) {
    let visit = test.client.visit.as_ref().unwrap();
    let mobs = &test.world.populations.0[&visit.population()];
    (
        visit.cells().spell_fog_at(x, y),
        mobs.level().spell_fog_at(x, y),
    )
}

/// Sets the levels' spell fog as it is now, as every tick does.
fn sync(test: &mut TestClient) {
    let alone = std::slice::from_mut(&mut test.client);
    crate::sites::sync_spell_marks(alone, &mut test.world);
}

#[test]
fn fog_lies_round_the_caster_for_players_and_mobs() {
    let mut test = magician();
    for effect in [Effect::Water, Effect::Air] {
        let skills = &mut test.client.sheet.skills;
        skills.practise(effect.skill(), practice_for(10));
    }
    let practised = |test: &TestClient| {
        let skills = &test.client.sheet.skills;
        [Effect::Water, Effect::Air].map(|effect| skills.practice(effect.skill()))
    };
    let before = practised(&test);
    let told = cast(
        &mut test,
        &on_self(&[(Effect::Water, 2), (Effect::Air, 2)]),
        None,
    );
    sync(&mut test);
    let (x, y) = test.client.visit.as_ref().unwrap().position();
    let thick = Cloud::Fog.density(2);
    assert_eq!(fog_at(&test, (x, y)), (thick, thick));
    let news = told.iter().find_map(|message| match message {
        ServerMessage::Spell(SpellNews::Clouds {
            millis, density, ..
        }) => Some((*millis, *density)),
        _ => None,
    });
    assert_eq!(news, Some(((FOG_SECONDS * 2 * 1000) as u32, thick)));
    let after = practised(&test);
    assert!(
        after[0] > before[0] && after[1] > before[1],
        "Water and Air practised"
    );
}

#[test]
fn steam_over_fog_gives_way_to_the_fog_again() {
    let mut test = magician();
    let visit = test.client.visit.as_ref().unwrap();
    let (x, y) = visit.position();
    let key = visit.plant_key(x, y);
    let tick = test.world.action_clock.ticks();
    let fog = Cloud::Fog.density(1);
    test.world.spell_marks.fog(key, fog, tick + 100);
    test.world.spell_marks.fog(key, STEAM, tick + 10);
    sync(&mut test);
    assert_eq!(fog_at(&test, (x, y)), (STEAM, STEAM));
    test.world.action_clock.advance(10);
    sync(&mut test);
    assert_eq!(fog_at(&test, (x, y)), (fog, fog), "the steam cleared");
    test.world.action_clock.advance(90);
    sync(&mut test);
    assert_eq!(fog_at(&test, (x, y)), (0, 0), "all clear");
}

#[test]
fn fog_comes_and_goes_for_mobs_with_nobody_there() {
    let mut test = magician();
    let visit = test.client.visit.as_ref().unwrap();
    let (x, y) = visit.position();
    let key = visit.plant_key(x, y);
    let tick = test.world.action_clock.ticks();
    let fog = Cloud::Fog.density(1);
    test.world.spell_marks.fog(key, fog, tick + 10);
    crate::sites::sync_spell_marks(&mut [], &mut test.world);
    assert_eq!(fog_at(&test, (x, y)), (0, fog), "for the mobs alone");
    test.world.action_clock.advance(10);
    crate::sites::sync_spell_marks(&mut [], &mut test.world);
    assert_eq!(fog_at(&test, (x, y)), (0, 0), "cleared for them too");
}
