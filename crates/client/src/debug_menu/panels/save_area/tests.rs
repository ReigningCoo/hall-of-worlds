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

/// The panel opens by setting the dropdown's value to the size kept.
#[test]
fn its_dropdowns_values_are_the_sizes() {
    let mut from = 0;
    for size in SIZES {
        let option = format!(r#"<option value="{size}">"#);
        let at = SAVE_AREA.source[from..].find(&option);
        from += at.unwrap_or_else(|| panic!("{size} is missing, or out of order"));
    }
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
