use super::*;

#[test]
fn files_in_the_assets_folder_are_paths_to_load() {
    let path = asset_file("sounds/my_mod/slash_1.ogg").unwrap();
    assert_eq!(path.to_string(), "sounds/my_mod/slash_1.ogg");
    assert!(asset_file("sounds/my_mod/../ui/click.ogg").is_ok());
}

#[test]
fn paths_that_cant_be_loaded_are_refused() {
    for file in [
        "",
        "../outside.ogg",
        "a/../../outside.ogg",
        "/a.ogg",
        "a.ogg#",
    ] {
        assert!(asset_file(file).is_err(), "{file:?}");
    }
}
