use super::*;

/// Bevy warns of a picture with nothing in it that asks for an older one's
/// pixels, each time one is made.
#[test]
fn a_page_starts_empty_and_copies_nothing() {
    let page = page_image(UVec2::splat(PAGE_PIXELS));
    assert!(page.data.is_none());
    assert!(!page.copy_on_resize);
}
