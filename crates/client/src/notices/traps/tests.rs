use shared::item::Quality;

use super::*;

fn set(arrows: u8) -> String {
    let quality = Quality::Common;
    let laid = Landed::TrapSet(Ok(TrapLaid { quality, arrows }));
    trap_words(&laid).expect("a trap's")
}

#[test]
fn an_arrow_trap_says_how_many_arrows_it_took() {
    assert_eq!(set(12), "Set a Common trap, loaded with 12 arrows");
    assert_eq!(set(1), "Set a Common trap, loaded with 1 arrow");
    assert_eq!(set(0), "Set a Common trap");
}

#[test]
fn with_no_arrows_it_says_so() {
    let refused = Landed::TrapSet(Err(SetRefused::NoArrows));
    let said = trap_words(&refused).expect("a trap's");
    assert!(said.contains("no arrows"), "{said}");
}
