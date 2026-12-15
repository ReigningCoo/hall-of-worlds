use super::*;

#[test]
fn icon_names_lose_their_folder_and_ending() {
    assert_eq!(
        icon_name("icons/lorc/pointy-sword.png"),
        "lorc/pointy-sword"
    );
    assert_eq!(icon_name("lorc/magic-swirl"), "lorc/magic-swirl");
}
