use super::*;

#[test]
fn shrinking_averages_and_ignores_the_colour_of_see_through_pixels() {
    let data = [
        200, 0, 0, 255, /**/ 0, 255, 0, 0, //
        100, 0, 0, 255, /**/ 0, 255, 0, 0,
    ];
    let pixels = shrink_pixels(&data, 2, (0, 0, 2), 1);
    assert_eq!(pixels, [150, 0, 0, 127]);
}

#[test]
fn a_border_goes_round_what_is_solid() {
    let mut pixels = vec![0; 3 * 3 * 4];
    pixels[16..20].copy_from_slice(&[9, 9, 9, 255]);
    let bordered = with_border(&pixels, 3);
    for (i, pixel) in bordered.chunks(4).enumerate() {
        let expected = if i == 4 {
            [9, 9, 9, 255]
        } else {
            [0, 0, 0, 255]
        };
        assert_eq!(pixel, expected);
    }
}

#[test]
fn shrinking_can_take_part_of_a_picture() {
    let data = [
        1, 1, 1, 255, /**/ 2, 2, 2, 255, //
        3, 3, 3, 255, /**/ 4, 4, 4, 255,
    ];
    assert_eq!(shrink_pixels(&data, 2, (1, 1, 1), 1), [4, 4, 4, 255]);
}

/// Any picture, all one colour.
fn plain(size: u32) -> Vec<u8> {
    vec![255; (size * size * 4) as usize]
}

#[test]
fn a_picture_is_drawn_once_for_sizes_near_each_other() {
    let mut sprites = Sprites::default();
    let mut drawings = 0;
    for size in 22..=42 {
        sprites.make("a", size, |big| {
            drawings += 1;
            plain(big)
        });
        assert_eq!(sprites.get("a", None, size).unwrap().size, size);
    }
    assert_eq!(drawings, 1);
}

#[test]
fn what_the_last_redraw_did_not_use_goes_once_there_is_too_much() {
    let mut sprites = Sprites::default();
    sprites.start_redraw();
    sprites.make("old", 30, plain);
    sprites.make("still", 30, plain);
    sprites.start_redraw();
    sprites.make("still", 30, plain);
    sprites.tidy(MOST_BYTES);
    assert!(sprites.get("old", None, 30).is_some(), "there is room");
    sprites.tidy(0);
    assert!(sprites.get("old", None, 30).is_none());
    assert!(sprites.get("still", None, 30).is_some());
    sprites.forget();
    assert!(sprites.get("still", None, 30).is_none());
}
