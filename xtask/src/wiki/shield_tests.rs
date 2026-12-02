//! The shields' pages (shields plan PR 2).

use std::path::Path;

use shared::shield::{Design, Family, designs};

use super::blunt_words::file_name;
use super::shield_family::made;
use super::shield_lines::LINES;

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("the workspace root")
}

fn shown() -> Vec<Design> {
    Family::ALL.into_iter().flat_map(made).collect()
}

/// Every design has its line, and every line is a design's.
#[test]
fn every_shield_has_a_line() {
    for design in shown() {
        let name = design.name();
        assert!(
            LINES.iter().any(|(line, _)| *line == name),
            "{name} has no line in wiki/shield_lines.rs"
        );
    }
    for (name, _) in LINES {
        assert!(
            designs().any(|design| design.name() == *name),
            "{name} in wiki/shield_lines.rs is no shield design"
        );
    }
}

/// Every design's page shows a picture that is there, and no two share a
/// file name.
#[test]
fn every_shield_has_a_picture() {
    let mut files: Vec<String> = Vec::new();
    for design in shown() {
        let file = file_name(design.name());
        assert!(!files.contains(&file), "two shields are {file}");
        let picture = root().join(format!("docs/assets/shields/{file}.png"));
        assert!(
            picture.exists(),
            "{} is missing: run `cargo xtask wiki --pictures`",
            picture.display()
        );
        files.push(file);
    }
}
