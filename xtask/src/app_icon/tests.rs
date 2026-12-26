use super::*;
use image::{Rgba, RgbaImage};

fn root() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

/// Run `cargo xtask app-icon` if this fails.
#[test]
fn the_pictures_kept_are_made_from_the_art() {
    for &size in PNGS {
        let made = picture::rounded(&picture::read(&root().join(ART), size).unwrap());
        let kept = picture::read(&root().join(OUT), size).unwrap();
        assert!(made == kept, "icon-{size}.png");
    }
    let largest = picture::read(&root().join(ART), LARGEST).unwrap();
    let kept = image::open(root().join(OUT).join("ios-icon-1024.png")).unwrap();
    assert!(largest == kept.into_rgba8(), "ios-icon-1024.png");
}

#[test]
fn only_the_corners_are_rounded_off() {
    let shaped = picture::rounded(&RgbaImage::from_pixel(48, 48, Rgba([9, 8, 7, 255])));
    for corner in [(0, 0), (47, 0), (0, 47), (47, 47)] {
        assert_eq!(shaped.get_pixel(corner.0, corner.1).0[3], 0, "{corner:?}");
    }
    for edge in [(24, 0), (0, 24), (47, 24), (24, 47), (24, 24)] {
        assert_eq!(shaped.get_pixel(edge.0, edge.1).0[3], 255, "{edge:?}");
    }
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
