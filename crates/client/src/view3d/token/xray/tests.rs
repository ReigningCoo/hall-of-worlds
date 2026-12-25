use super::*;

fn light() -> XrayLight {
    XrayLight {
        place: Handle::default(),
        light: Handle::default(),
    }
}

/// White edges glared in the dark (owner: they dim with the light round the
/// player).
#[test]
fn white_dims_with_the_light_and_is_whole_without_it() {
    for mut white in [XrayMaterial::white_fill(), XrayMaterial::white_outline()] {
        assert!(white.wants_light(Some(&light())));
        white.set_light(Some(&light()));
        assert_eq!(white.params.lit.x, 1.0);
        assert!(!white.wants_light(Some(&light())));
        white.set_light(None);
        assert_eq!(white.params.lit.x, 0.0);
    }
}

#[test]
fn creatures_colours_never_dim() {
    let mut green = XrayMaterial::outline(Color::srgb(0.0, 1.0, 0.0));
    assert!(!green.wants_light(Some(&light())));
    green.set_light(Some(&light()));
    assert_eq!(green.params.lit.x, 0.0);
}
