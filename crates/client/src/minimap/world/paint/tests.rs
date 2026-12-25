use super::*;

#[test]
fn floor_rounds_down_on_both_sides_of_zero() {
    assert_eq!(floor(2.7), 2);
    assert_eq!(floor(2.0), 2);
    assert_eq!(floor(-0.5), -1);
    assert_eq!(floor(-3.0), -3);
    assert_eq!(floor(-3.2), -4);
}

#[test]
fn a_chunk_forgotten_since_is_left_as_parchment() {
    let chunk = ChunkPos { x: 0, y: 0 };
    let points = (CHUNK_SIZE * CHUNK_SIZE) as usize;
    let mut tiles = WorldTiles::default();
    tiles.tiles.insert(
        (chunk.x, chunk.y),
        Tile {
            step: 1,
            across: CHUNK_SIZE as usize,
            colours: vec![[1, 2, 3]; points],
            slopes: vec![[0.0, 0.0]; points],
        },
    );
    let width = 10 * CHUNK_SIZE;
    let view = Projection {
        centre: (2.0, 2.0),
        middle: (1.0, 1.0),
        units_per_pixel: 1.0,
        right: Projection::NORTH_UP.0,
        down: Projection::NORTH_UP.1,
    };
    let painted = |known: &KnownPois| {
        let mut pixels = vec![0; 2 * 2 * 4];
        let mut canvas = Canvas {
            pixels: &mut pixels,
            width: 2,
            height: 2,
        };
        tiles.draw(&mut canvas, &view, (width, known), f32::MAX, [9, 9, 9]);
        [pixels[0], pixels[1], pixels[2]]
    };
    let mut known = KnownPois::new(width);
    known.insert(chunk, None, None);
    assert_eq!(painted(&known), [1, 2, 3]);
    known.forget_all();
    assert_eq!(painted(&known), [9, 9, 9]);
}
