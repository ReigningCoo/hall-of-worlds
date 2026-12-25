use super::*;
use shared::protocol::BrokenGate;

fn picture(state: Option<GateState>) -> GatePicture {
    let broken = state.map(|state| BrokenGate {
        place: 3,
        state,
        open: true,
    });
    GatePicture::of(
        3,
        &BrokenGates(broken.into_iter().map(|gate| (3, gate)).collect()),
    )
}

/// How bright the picture's solid pixels are in all.
fn brightness(picture: GatePicture) -> u64 {
    let pixels = picture.draw(48);
    let solid = pixels.as_chunks::<4>().0.iter().filter(|p| p[3] > 128);
    solid
        .map(|p| p[..3].iter().map(|&c| u64::from(c)).sum::<u64>())
        .sum()
}

#[test]
fn each_state_has_a_picture_of_its_own() {
    let whole = picture(None);
    let half = picture(Some(GateState::Recovering { share: 400 }));
    let dark = picture(Some(GateState::Dark));
    assert!(brightness(whole) > brightness(half));
    assert!(brightness(half) > brightness(dark));
    assert_ne!(whole.name(), half.name());
    assert_ne!(half.name(), dark.name());
}

#[test]
fn a_gate_recovering_is_not_drawn_again_each_second() {
    let recovering = |share| picture(Some(GateState::Recovering { share }));
    assert_eq!(recovering(100), recovering(101));
}
