use super::*;
use image::{Rgba, RgbaImage};

fn root() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

/// Run `cargo xtask app-icon` if this fails.
#[test]
fn the_pictures_kept_are_made_from_the_art() {
    let read = |folder: &str, name: &str, size| picture::read(&root().join(folder), name, size);
    for &size in PNGS {
        let same = read(ART, "icon", size).unwrap() == read(OUT, "icon", size).unwrap();
        assert!(same, "icon-{size}.png");
    }
    let square = read(ART, SQUARE, LARGEST).unwrap();
    assert!(square == read(OUT, "ios-icon", LARGEST).unwrap(), "iOS");
    let round = picture::shrunk(&read(ART, ROUND, LARGEST).unwrap(), ANDROID);
    assert!(
        round == read(OUT, "android-icon", ANDROID).unwrap(),
        "Android"
    );
}

/// Windows shows a size it finds as it is, and blurs one it doesn't.
#[test]
fn the_programs_icon_holds_every_size_as_drawn() {
    let art = |&size: &u32| {
        let picture = picture::read(&root().join(ART), "icon", size).unwrap();
        (size, picture::png(&picture).unwrap())
    };
    let made = ico::ico(&ICO_SIZES.iter().map(art).collect::<Vec<_>>());
    let kept = std::fs::read(root().join(OUT).join("icon.ico")).unwrap();
    assert!(made == kept);
}

#[test]
fn the_gate_is_cut_out_but_phones_icons_are_full_squares() {
    let clear = |name: &str, size| {
        let picture = picture::read(&root().join(OUT), name, size).unwrap();
        picture.pixels().filter(|pixel| pixel.0[3] == 0).count()
    };
    for &size in PNGS {
        assert!(clear("icon", size) > 0, "icon-{size}.png");
    }
    assert_eq!(clear("ios-icon", LARGEST), 0);
    assert_eq!(clear("android-icon", ANDROID), 0);
}

#[test]
fn a_full_square_has_no_alpha_channel() {
    let square = RgbaImage::from_pixel(4, 4, Rgba([9, 8, 7, 255]));
    let file = picture::png(&square).unwrap();
    let read = image::load_from_memory(&file).unwrap();
    assert_eq!(read.color(), image::ColorType::Rgb8);
}

#[test]
fn an_ico_points_at_each_png() {
    let pngs = [(16, vec![1, 2, 3]), (256, vec![4, 5])];
    let file = ico::ico(&pngs);
    assert_eq!(&file[..6], &[0, 0, 1, 0, 2, 0]);
    // The first entry: 16 square, 3 bytes, after the header and two entries.
    assert_eq!(file[6], 16);
    assert_eq!(&file[14..18], &3u32.to_le_bytes());
    assert_eq!(&file[18..22], &38u32.to_le_bytes());
    // 256 is written as 0.
    assert_eq!(file[22], 0);
    assert_eq!(&file[38..], &[1, 2, 3, 4, 5]);
}

#[test]
fn an_icns_holds_each_png_after_its_type_and_length() {
    let pngs = [(b"icp4", vec![1, 2, 3]), (b"ic10", vec![4])];
    let file = icns::icns(&pngs);
    assert_eq!(&file[..4], b"icns");
    assert_eq!(&file[4..8], &(file.len() as u32).to_be_bytes());
    assert_eq!(&file[8..12], b"icp4");
    assert_eq!(&file[12..16], &11u32.to_be_bytes());
    assert_eq!(&file[16..19], &[1, 2, 3]);
    assert_eq!(&file[19..23], b"ic10");
    assert_eq!(&file[23..27], &9u32.to_be_bytes());
    assert_eq!(&file[27..], &[4]);
}
