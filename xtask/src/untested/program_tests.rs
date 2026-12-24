//! Tests in a program's own file.

/// Lines (from 1) that are a test, or bring in another file, where there could
/// be one: these programs are one file each, with their code in the library.
pub(super) fn find(text: &str) -> Vec<(usize, String)> {
    text.lines()
        .enumerate()
        .filter_map(|(index, line)| {
            let line = line.trim();
            let what = if line.starts_with("//") {
                return None;
            } else if is_test_attribute(line) {
                "a test that never runs"
            } else if brings_in_a_file(line) {
                "another file in a program without tests: put it in the library"
            } else {
                return None;
            };
            Some((index + 1, what.to_owned()))
        })
        .collect()
}

/// `#[test]`, `#[tokio::test]`, `#[cfg(test)]` and the like: `test` as a word
/// in an attribute.
fn is_test_attribute(line: &str) -> bool {
    line.split("#[").skip(1).any(|attribute| {
        let attribute = attribute.split(']').next().unwrap_or(attribute);
        attribute
            .split(|c: char| !c.is_alphanumeric() && c != '_')
            .any(|word| word == "test")
    })
}

/// `mod name;` (whatever it is visible to), or `include!`.
fn brings_in_a_file(line: &str) -> bool {
    let is_mod = line.ends_with(';') && line.split_whitespace().rev().nth(1) == Some("mod");
    is_mod || line.contains("include!")
}
