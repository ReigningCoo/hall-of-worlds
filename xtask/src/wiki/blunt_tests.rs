//! The blunt weapons' pages (blunt weapons plan PR 10).

use std::path::Path;

use shared::blunt::{Family, named_weapons};

use super::blunt_lines::LINES;
use super::blunt_words::file_name;
use super::pages;

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("the workspace root")
}

fn named() -> Vec<&'static str> {
    Family::ALL.into_iter().flat_map(named_weapons).collect()
}

/// Every named blunt weapon has its line, and every line a weapon.
#[test]
fn every_blunt_weapon_has_a_line() {
    let named = named();
    for name in &named {
        assert!(
            LINES.iter().any(|(line, _)| line == name),
            "{name} has no line in wiki/blunt_lines.rs"
        );
    }
    for (name, _) in LINES {
        assert!(
            named.contains(name),
            "{name} in wiki/blunt_lines.rs is no named blunt weapon"
        );
    }
}

/// Every named blunt weapon's page shows a picture that is there, and no two
/// share a file name.
#[test]
fn every_blunt_weapon_has_a_picture() {
    let mut files: Vec<String> = Vec::new();
    for name in named() {
        let file = file_name(name);
        assert!(!files.contains(&file), "two blunt weapons are {file}");
        let picture = root().join(format!("docs/assets/blunt-weapons/{file}.png"));
        assert!(
            picture.exists(),
            "{} is missing: run `cargo xtask wiki --pictures`",
            picture.display()
        );
        files.push(file);
    }
}

/// File names are plain: lower case letters, digits and hyphens.
#[test]
fn blunt_file_names_are_plain() {
    assert_eq!(file_name("Cat o' Nine Tails"), "cat-o-nine-tails");
    assert_eq!(file_name("Plançon à Picot"), "plancon-a-picot");
    assert_eq!(file_name("Ōtsuchi"), "otsuchi");
    for name in named() {
        let file = file_name(name);
        let plain =
            (file.chars()).all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
        assert!(plain, "{file}");
    }
}

/// No weapon's page tells of a hidden part: only its holder learns of one.
#[test]
fn blunt_pages_keep_hidden_parts_out() {
    for (path, text) in pages(root()).expect("the pages") {
        if !path.starts_with("docs/blunt-weapons") || path.ends_with("blunt-weapons/index.md") {
            continue;
        }
        assert!(
            !text.to_lowercase().contains("hidden"),
            "{} speaks of a hidden part",
            path.display()
        );
    }
}
