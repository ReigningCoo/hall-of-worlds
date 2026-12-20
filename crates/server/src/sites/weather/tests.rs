use super::*;
use crate::connections::tests::TestClient;
use shared::protocol::ClientMessage;

/// Everything the test client has been sent since last asked.
fn answers(test: &TestClient) -> Vec<ServerMessage> {
    std::iter::from_fn(|| test.end.receive().ok().flatten()).collect()
}

/// A player exploring the wilderness from where they started, its clock
/// stopped so the weather stays put.
fn in_the_wilderness() -> TestClient {
    let mut test = TestClient::new();
    test.world.server_clock.pause();
    test.send(&[ClientMessage::Down]);
    assert!(test.client.visit.as_ref().unwrap().is_wilderness());
    answers(&test);
    test
}

/// The weather the test client is told now.
fn told(test: &mut TestClient) -> Vec<LevelWeather> {
    tell_weather(std::slice::from_mut(&mut test.client), &mut test.world);
    let told = answers(test).into_iter().filter_map(|answer| match answer {
        ServerMessage::Weather(weather) => Some(weather),
        _ => None,
    });
    told.collect()
}

fn outdoor_fog(test: &TestClient) -> FogDensity {
    test.client.visit.as_ref().unwrap().cells().outdoor_fog()
}

#[test]
fn told_on_entering_then_only_when_it_changes() {
    let mut test = in_the_wilderness();
    let first = told(&mut test);
    assert_eq!(first.len(), 1);
    assert_eq!(outdoor_fog(&test), first[0].fog);
    // The same minute, nothing new.
    assert_eq!(told(&mut test), []);
    // A new minute with the same weather: still nothing.
    test.world.level_weather.minute = None;
    assert_eq!(told(&mut test), []);
    // On another map, told again.
    test.client.changed_map();
    assert_eq!(told(&mut test), first);
}

#[test]
fn fog_here_lays_thick_fog_and_takes_it_away() {
    let mut test = in_the_wilderness();
    let weather = told(&mut test)[0];
    test.send(&[ClientMessage::DevFog]);
    let fogged = told(&mut test);
    assert_eq!(fogged.len(), 1);
    assert_eq!(fogged[0].fog, FORCED_FOG);
    assert_eq!(outdoor_fog(&test), FORCED_FOG);
    test.send(&[ClientMessage::DevFog]);
    assert_eq!(told(&mut test), [weather]);
    assert_eq!(outdoor_fog(&test), weather.fog);
}

#[test]
fn the_wilderness_goes_by_the_block_its_player_is_in() {
    let test = in_the_wilderness();
    let (x, y) = test.client.visit.as_ref().unwrap().position();
    let point = point_of(&test.client);
    let block = |cell: i64| cell.div_euclid(BLOCK_SIZE);
    assert_eq!(block(point.0 * SCALE), block(x));
    assert_eq!(block(point.1 * SCALE), block(y));
}
