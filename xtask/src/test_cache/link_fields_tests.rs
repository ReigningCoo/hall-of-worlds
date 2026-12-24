use super::link_fields::left_out;

/// Where things are in `program`'s file.
const HEADER: usize = 0x40;
const OPTIONAL: usize = HEADER + 24;
const SECTIONS: usize = OPTIONAL + 240;
const LINKED: usize = HEADER + 8;
const CHECKSUM: usize = OPTIONAL + 64;
const DEBUG_TABLE: usize = 0x200;
const DEBUG_LINKED: usize = DEBUG_TABLE + 4;
const DEBUG_DATA: usize = 0x240;
const DEBUG_ID: usize = DEBUG_DATA + 4;
const DEBUG_PATH: usize = DEBUG_DATA + 24;
const CODE: usize = 0x300;

fn put(file: &mut [u8], at: usize, value: u32) {
    file[at..at + 4].copy_from_slice(&value.to_le_bytes());
}

/// The smallest Windows program with a debug file: one section of data (at
/// 0x1000 once loaded) and one of code, no byte of them zero.
fn program() -> Vec<u8> {
    let mut file = vec![0; 0x200];
    file.resize(0x400, 0xcc);
    file[..2].copy_from_slice(b"MZ");
    put(&mut file, 60, HEADER as u32);
    file[HEADER..HEADER + 4].copy_from_slice(b"PE\0\0");
    file[HEADER + 6] = 2; // sections
    put(&mut file, LINKED, 0x1111_1111);
    file[HEADER + 20] = 240; // the optional header's size
    put(&mut file, OPTIONAL, 0x20b);
    put(&mut file, CHECKSUM, 0x2222_2222);
    put(&mut file, OPTIONAL + 108, 16); // tables
    put(&mut file, OPTIONAL + 160, 0x1000);
    put(&mut file, OPTIONAL + 164, 28);
    for (header, loaded, offset, flags) in [
        (SECTIONS, 0x1000, DEBUG_TABLE, 0x4000_0040),
        (SECTIONS + 40, 0x2000, CODE, 0x6000_0020),
    ] {
        put(&mut file, header + 12, loaded);
        put(&mut file, header + 16, 0x100);
        put(&mut file, header + 20, offset as u32);
        put(&mut file, header + 36, flags);
    }
    put(&mut file, DEBUG_TABLE + 12, 2);
    put(&mut file, DEBUG_TABLE + 16, 32);
    put(&mut file, DEBUG_TABLE + 20, 0x1040);
    put(&mut file, DEBUG_TABLE + 24, DEBUG_DATA as u32);
    file[DEBUG_DATA..DEBUG_DATA + 4].copy_from_slice(b"RSDS");
    file
}

#[test]
fn only_what_linking_changes_is_left_out() {
    let before = program();
    let after = left_out(before.clone());
    let changed: Vec<usize> = (0..before.len())
        .filter(|&at| before[at] != after[at])
        .collect();
    let expected: Vec<usize> = [
        (LINKED, 4),
        (CHECKSUM, 4),
        (DEBUG_LINKED, 4),
        (DEBUG_ID, 16),
    ]
    .into_iter()
    .flat_map(|(at, size)| at..at + size)
    .collect();
    assert_eq!(changed, expected);
}

#[test]
fn linking_again_changes_nothing_but_code_and_data_do() {
    let same = left_out(program());
    for at in [LINKED, CHECKSUM, DEBUG_LINKED, DEBUG_ID, DEBUG_ID + 15] {
        let mut linked_again = program();
        linked_again[at] ^= 1;
        assert!(left_out(linked_again) == same, "a link's field at {at:#x}");
    }
    for at in [DEBUG_PATH, CODE, 0x3ff, SECTIONS] {
        let mut changed = program();
        changed[at] ^= 1;
        assert!(left_out(changed) != same, "a real change at {at:#x}");
    }
}

#[test]
fn a_file_not_as_expected_keeps_every_byte() {
    type Change = fn(&mut Vec<u8>);
    let surprises: [(&str, Change); 9] = [
        ("not a Windows program", |file| file[0] = 0x7f),
        ("no PE header", |file| file[HEADER] = 0),
        ("its header past the end", |file| put(file, 60, u32::MAX)),
        ("32-bit", |file| put(file, OPTIONAL, 0x10b)),
        ("too few tables", |file| put(file, OPTIONAL + 108, 6)),
        ("the debug table in no section", |file| {
            put(file, OPTIONAL + 160, 0x9000);
        }),
        ("the debug table in code", |file| {
            put(file, OPTIONAL + 160, 0x2000);
        }),
        ("another kind of debug id", |file| file[DEBUG_DATA] = b'N'),
        ("cut short", |file| file.truncate(DEBUG_DATA)),
    ];
    for (what, change) in surprises {
        let mut file = program();
        change(&mut file);
        assert!(left_out(file.clone()) == file, "{what}");
    }
    assert!(left_out(Vec::new()).is_empty());
}

#[test]
fn a_program_with_no_debug_file_leaves_out_only_the_header_fields() {
    let mut file = program();
    put(&mut file, OPTIONAL + 164, 0);
    let after = left_out(file.clone());
    assert_eq!(after[DEBUG_TABLE..], file[DEBUG_TABLE..]);
    assert_eq!(after[LINKED..LINKED + 4], [0; 4]);
}

/// The layout as the linker in use really writes it: this test's own program.
#[cfg(windows)]
#[test]
fn a_real_program_is_as_expected() {
    let file = std::fs::read(std::env::current_exe().unwrap()).unwrap();
    let after = left_out(file.clone());
    let changed = (0..file.len()).filter(|&at| file[at] != after[at]).count();
    assert!((1..=64).contains(&changed), "{changed} bytes left out");
}
