use super::*;
use crate::bonus::EndsOn;
use crate::ranged::Tangle;

fn from(source: Source) -> Effect {
    Effect {
        source,
        bonuses: Vec::new(),
        start: 100,
        end: Some(160),
        ends_on: EndsOn::NOTHING,
    }
}

#[test]
fn what_holds_still_does_so_until_it_ends() {
    for source in [
        Source::Alcohol(Stage::Collapsed),
        Source::Spell(PARALYSED),
        Source::Gazed,
        Source::Entangled(Tangle::Netted),
        Source::Entangled(Tangle::Constricted),
    ] {
        let effect = from(source);
        assert_eq!(effect.held_for(100), 60, "{source:?}");
        assert_eq!(effect.held_for(150), 10, "{source:?}");
        assert_eq!(effect.held_for(200), 0, "{source:?}");
    }
}

#[test]
fn nothing_else_holds() {
    for source in [
        Source::Alcohol(Stage::VeryDrunk),
        Source::Entangled(Tangle::Slowed),
        Source::Poison,
    ] {
        assert_eq!(from(source).held_for(100), 0, "{source:?}");
    }
}
