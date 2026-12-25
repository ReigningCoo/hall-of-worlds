use super::*;

#[test]
fn garrick_speaks_of_the_first_three_deaths_once_each() {
    let mut deaths = DeathsSave::default();
    assert_eq!(deaths.owed(), None);
    let mut said = Vec::new();
    for _ in 0..6 {
        deaths.died();
        said.push(deaths.owed());
        deaths.untold = false;
        assert_eq!(deaths.owed(), None);
    }
    let three = [
        Tutorial::FirstDeath,
        Tutorial::SecondDeath,
        Tutorial::LaterDeath,
    ];
    assert_eq!(said[..3], three.map(Some));
    assert_eq!(said[3..], [None; 3]);
}

#[test]
fn a_death_unheard_gives_way_to_the_next() {
    let mut deaths = DeathsSave::default();
    deaths.died();
    deaths.died();
    assert_eq!(deaths.owed(), Some(Tutorial::SecondDeath));
}
