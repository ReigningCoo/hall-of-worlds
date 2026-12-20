use super::*;

#[test]
fn the_panel_is_good_markup() {
    SAVE_AREA.assert_good();
}

#[test]
fn its_sizes_can_be_saved() {
    assert!(SIZES.iter().all(|size| SQUARE_SIZES.contains(size)));
    assert!(SIZES.contains(&DEFAULT_SQUARE));
}

#[test]
fn a_name_must_be_good() {
    let mut form = SaveAreaForm::default();
    assert!(!form.is_good());
    form.name = "my tavern".into();
    assert!(!form.is_good());
    form.name = "my_tavern".into();
    assert!(form.is_good());
}
