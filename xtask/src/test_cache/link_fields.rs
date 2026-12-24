//! What a Windows program holds that changes each time it is linked, even
//! from the same code: when it was linked, its checksum, and the id that pairs
//! it with its debug file (`.pdb`). Left out of a test binary's key, so linking
//! again doesn't run its tests again.
//!
//! Only these few bytes, each found by the file's own tables. A file that
//! isn't laid out exactly as expected keeps all its bytes, so the worst a
//! surprise can do is run tests that needn't have been.
//!
//! The layout is Microsoft's PE format:
//! <https://learn.microsoft.com/windows/win32/debug/pe-format>.

use std::ops::Range;

/// A 64-bit program's optional header starts with this.
const PE32_PLUS: u16 = 0x20b;
/// Where the list of tables starts in the optional header, and the debug
/// table's place in it.
const TABLES: usize = 112;
const DEBUG_TABLE: usize = 6;
/// The size of one table's entry in that list: an address and a size.
const TABLE_ENTRY: usize = 8;
const SECTION_HEADER: usize = 40;
/// The size of one debug table entry, and the type that names the `.pdb`.
const DEBUG_ENTRY: usize = 28;
const CODEVIEW: u32 = 2;
/// Set on a section that holds code.
const EXECUTABLE: u32 = 0x2000_0000;

/// The program with those fields zeroed, or as it was if it isn't a Windows
/// program laid out as expected.
pub(crate) fn left_out(mut program: Vec<u8>) -> Vec<u8> {
    // All found before any is zeroed: it is all of them or none.
    for field in fields(&program).unwrap_or_default() {
        program[field].fill(0);
    }
    program
}

/// Where the fields are, or `None` if anything isn't as expected.
fn fields(file: &[u8]) -> Option<Vec<Range<usize>>> {
    expect(file.starts_with(b"MZ"))?;
    let header = u32_at(file, 60)? as usize;
    expect(bytes(file, header, 4)? == b"PE\0\0")?;
    let optional = header.checked_add(24)?;
    let optional_size = u16_at(file, header + 20)? as usize;
    expect(u16_at(file, optional)? == PE32_PLUS)?;
    let debug = TABLES + DEBUG_TABLE * TABLE_ENTRY;
    expect(optional_size >= debug + TABLE_ENTRY)?;
    expect(u32_at(file, optional + 108)? as usize > DEBUG_TABLE)?;

    // When it was linked, and its checksum.
    let mut found = vec![field(header + 8, 4), field(optional + 64, 4)];

    let sections = Sections {
        file,
        start: optional + optional_size,
        count: u16_at(file, header + 6)? as usize,
    };
    let table = u32_at(file, optional + debug)?;
    let size = u32_at(file, optional + debug + 4)? as usize;
    expect(size.is_multiple_of(DEBUG_ENTRY))?;
    if size == 0 {
        return Some(found);
    }
    let table = sections.place(table, size)?;
    for entry in (table..table + size).step_by(DEBUG_ENTRY) {
        // When it was linked, again.
        found.push(field(entry + 4, 4));
        if u32_at(file, entry + 12)? == CODEVIEW {
            let size = u32_at(file, entry + 16)? as usize;
            let data = sections.place(u32_at(file, entry + 20)?, size)?;
            expect(data == u32_at(file, entry + 24)? as usize)?;
            expect(size > 24 && bytes(file, data, 4)? == b"RSDS")?;
            // The debug file's id; its path, after it, stays.
            found.push(field(data + 4, 16));
        }
    }
    Some(found)
}

/// The headers saying which part of the file each section is.
struct Sections<'a> {
    file: &'a [u8],
    start: usize,
    count: usize,
}

impl Sections<'_> {
    /// Where in the file `size` bytes are that will be at `address` once
    /// loaded, if they are all in one section and it isn't code.
    fn place(&self, address: u32, size: usize) -> Option<usize> {
        let address = address as usize;
        for index in 0..self.count {
            let header = self.start + index * SECTION_HEADER;
            let loaded = u32_at(self.file, header + 12)? as usize;
            let stored = u32_at(self.file, header + 16)? as usize;
            let offset = u32_at(self.file, header + 20)? as usize;
            if address >= loaded && address + size <= loaded + stored {
                expect(u32_at(self.file, header + 36)? & EXECUTABLE == 0)?;
                let place = offset + (address - loaded);
                return bytes(self.file, place, size).map(|_| place);
            }
        }
        None
    }
}

fn field(start: usize, size: usize) -> Range<usize> {
    start..start + size
}

/// `None` unless it holds, so that `?` stops at the first surprise.
fn expect(holds: bool) -> Option<()> {
    holds.then_some(())
}

fn bytes(file: &[u8], start: usize, size: usize) -> Option<&[u8]> {
    file.get(start..start.checked_add(size)?)
}

fn u16_at(file: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_le_bytes(bytes(file, at, 2)?.try_into().ok()?))
}

fn u32_at(file: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_le_bytes(bytes(file, at, 4)?.try_into().ok()?))
}
