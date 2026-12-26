use super::*;
use crate::bonus::Source;
use crate::ranged::ms_ticks;

#[test]
fn only_pythons_and_wyrms_coils_constrict() {
    assert!(CreatureKind::Wyrm.constricts(Natural::Coils));
    assert!(CreatureKind::Python.constricts(Natural::Coils));
    assert!(!CreatureKind::Python.constricts(Natural::Bite));
    assert!(!CreatureKind::Viper.constricts(Natural::Coils));
}

#[test]
fn stronger_snakes_hold_longer_within_limits() {
    assert_eq!(coils_ms(100, 100), COILS_MS);
    assert!(coils_ms(200, 100) > coils_ms(100, 100));
    assert_eq!(coils_ms(1000, 10), HOLD_MS.1);
    assert_eq!(coils_ms(10, 1000), HOLD_MS.0);
}

#[test]
fn coils_hold_the_small_enough_still() {
    let held = coiled(
        CreatureKind::Python,
        Natural::Coils,
        Size::Medium,
        100,
        Size::Large,
        100,
        50,
    )
    .expect("a Large target is wrapped");
    assert_eq!(held.source, Source::Entangled(Tangle::Constricted));
    assert_eq!(held.end, Some(50 + ms_ticks(COILS_MS)));
    assert!(Tangle::Constricted.holds());
    let huge = coiled(
        CreatureKind::Python,
        Natural::Coils,
        Size::Medium,
        100,
        Size::Huge,
        100,
        50,
    );
    assert!(huge.is_none());
    let bite = coiled(
        CreatureKind::Python,
        Natural::Bite,
        Size::Medium,
        100,
        Size::Small,
        100,
        50,
    );
    assert!(bite.is_none());
}

#[test]
fn a_wyrm_lets_go_soon_however_strong_it_is() {
    let held_by = |snake: CreatureKind| {
        let sizes = (Size::Huge, Size::Medium);
        coiled(snake, Natural::Coils, sizes.0, 330, sizes.1, 100, 0)
            .and_then(|held| held.end)
            .expect("held")
    };
    assert_eq!(held_by(CreatureKind::Wyrm), ms_ticks(WYRM_MS));
    assert!(held_by(CreatureKind::Python) > held_by(CreatureKind::Wyrm) * 3);
}
