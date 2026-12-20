//! A macOS `.icns` file holding PNGs, written by hand: a header (`icns` and
//! the file's length), then each picture as its type, its length (with
//! these 8 bytes) and the PNG, lengths big-endian.

/// The `.icns` type of a PNG of `size` pixels square, as the Mac's app
/// icons use them (`@2x` sizes share the larger picture's type).
pub(super) fn kind(size: u32) -> Option<&'static [u8; 4]> {
    Some(match size {
        16 => b"icp4",
        32 => b"icp5",
        64 => b"icp6",
        128 => b"ic07",
        256 => b"ic08",
        512 => b"ic09",
        1024 => b"ic10",
        _ => return None,
    })
}

/// The file, from each picture's type and PNG bytes.
pub(super) fn icns(pngs: &[(&[u8; 4], Vec<u8>)]) -> Vec<u8> {
    let length = 8 + pngs.iter().map(|(_, png)| 8 + png.len()).sum::<usize>();
    let mut file = Vec::with_capacity(length);
    file.extend_from_slice(b"icns");
    file.extend_from_slice(&(length as u32).to_be_bytes());
    for (kind, png) in pngs {
        file.extend_from_slice(*kind);
        file.extend_from_slice(&((8 + png.len()) as u32).to_be_bytes());
        file.extend_from_slice(png);
    }
    file
}
