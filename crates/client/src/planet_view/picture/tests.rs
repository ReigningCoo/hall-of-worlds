use super::*;

#[test]
fn it_fills_a_little_a_frame_and_then_stops() {
    let mut images = Assets::<Image>::default();
    let mut picture = PlanetPicture::new(WorldSeed::new(1), &mut images);
    let style = SurfaceStyle::default();
    let mut frames = 0;
    while !picture.is_filled() {
        picture.fill(&style, &mut images);
        frames += 1;
        assert!(frames < 100_000);
    }
    assert!(frames > 1, "not all at once");
    let data = images.get(&picture.image).unwrap().data.clone().unwrap();
    // Land and sea, whatever they are.
    let first = &data[..4];
    assert!(data.as_chunks::<4>().0.iter().any(|pixel| pixel != first));
    picture.fill(&style, &mut images);
    assert_eq!(
        images.get(&picture.image).unwrap().data.as_ref(),
        Some(&data)
    );
}
