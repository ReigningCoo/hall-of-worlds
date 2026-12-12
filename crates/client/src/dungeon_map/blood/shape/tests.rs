use super::colour_for;

#[test]
fn fresh_is_solid_red_and_fades_out_at_the_end() {
    let fresh = colour_for(1.0);
    assert!(fresh[0] > fresh[1] * 10.0);
    assert!((fresh[3] - 0.9).abs() < 1e-6);
    // Still solid halfway, browner.
    let half = colour_for(0.5);
    assert!((half[3] - 0.9).abs() < 1e-6);
    assert!(half[0] < fresh[0]);
    assert!(colour_for(0.125)[3] < 0.5);
    assert_eq!(colour_for(0.0)[3], 0.0);
}
