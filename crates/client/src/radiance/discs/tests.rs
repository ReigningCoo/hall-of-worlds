use super::*;

#[test]
fn a_wider_disc_gives_the_same_light_round_it() {
    // What reaches d cells away: the glow × the share of rays the disc fills.
    let at = |cells: f32, d: f32| disc_gain(6, cells) * cells / (std::f32::consts::PI * d);
    for cells in [0.2, 0.4, 0.6, 0.8] {
        assert!((at(cells, 6.0) - 1.0).abs() < 1e-5);
        assert!((at(cells, 3.0) - at(0.2, 3.0)).abs() < 1e-5);
    }
}
