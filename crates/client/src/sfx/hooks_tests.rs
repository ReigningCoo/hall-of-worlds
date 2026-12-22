use std::fs;
use std::path::Path;

use super::bank::{BankFile, resolve};
use super::hooks::{all_keys, groups};

const PAGE: &str = include_str!("../../../../docs/sound.md");
const GAME_BANK: &str = include_str!("../../assets/sounds/banks/game.sounds.ron");
const START: &str =
    "<!-- sound keys: written from the game's hooks and bank; a test checks it -->\n";
const END: &str = "<!-- end of sound keys -->\n";

/// What plays for a key in the game's bank, as the page says it.
fn sound_of(bank: &BankFile, key: &str) -> String {
    match resolve(bank, key) {
        Some((found, _)) if found == key => "Its own".to_owned(),
        Some((found, _)) => format!("`{found}`'s"),
        None => "None yet".to_owned(),
    }
}

/// The page's list of keys, between its two comments.
fn key_list() -> String {
    let bank: BankFile = ron::from_str(GAME_BANK).expect("the game's bank reads");
    let mut text = String::from(START);
    for group in groups() {
        text.push_str(&format!("\n### `{}`\n\n{}\n\n", group.root, group.about));
        text.push_str("| Key | Sound |\n| --- | --- |\n");
        for key in &group.keys {
            text.push_str(&format!("| `{key}` | {} |\n", sound_of(&bank, key)));
        }
    }
    text.push('\n');
    text.push_str(END);
    text
}

#[test]
fn the_sound_page_lists_every_hook_key() {
    let page = PAGE.replace("\r\n", "\n");
    let start = page
        .find(START)
        .expect("docs/sound.md has the start comment");
    let end = page.find(END).expect("docs/sound.md has the end comment") + END.len();
    let wanted = key_list();
    assert!(
        page[start..end] == wanted,
        "docs/sound.md's list of keys is out of date; put this between its comments:\n{wanted}"
    );
}

/// The dotted keys written in one line of code: whole keys, and the start of
/// a key made with `format!` (`combat.swing.` from `"combat.swing.{}"`).
fn keys_in(line: &str) -> (Vec<String>, Vec<String>) {
    let code = line.trim_start();
    if code.starts_with("//") {
        return (Vec::new(), Vec::new());
    }
    let (mut whole, mut starts) = (Vec::new(), Vec::new());
    for (index, part) in line.split('"').enumerate() {
        if index % 2 == 0 {
            if part.contains("//") {
                break;
            }
            continue;
        }
        let (text, made) = match part.find('{') {
            Some(at) => (&part[..at], true),
            None => (part, false),
        };
        let dotted = text.split('.').count() > 1;
        let plain = text
            .chars()
            .all(|c| c.is_ascii_lowercase() || c == '_' || c == '.');
        let file = [".ron", ".ogg", ".wesl"]
            .iter()
            .any(|end| text.ends_with(end));
        if !dotted || !plain || file || !text.starts_with(|c: char| c.is_ascii_lowercase()) {
            continue;
        }
        match made {
            true => starts.push(text.to_owned()),
            false => whole.push(text.to_owned()),
        }
    }
    (whole, starts)
}

fn sources(folder: &Path, found: &mut Vec<(String, String)>) {
    for entry in fs::read_dir(folder)
        .expect("the client's sources read")
        .flatten()
    {
        let path = entry.path();
        let name = path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        if path.is_dir() {
            sources(&path, found);
        } else if name.ends_with(".rs")
            && !name.ends_with("tests.rs")
            && name != "hooks.rs"
            && name != "debug_api.rs"
        {
            let text = fs::read_to_string(&path).unwrap_or_default();
            if text.contains("SoundCue") || text.contains("SoundLoop") {
                found.push((path.display().to_string(), text));
            }
        }
    }
}

#[test]
fn every_key_a_hook_writes_is_listed() {
    let keys = all_keys();
    let roots: Vec<String> = groups()
        .iter()
        .map(|group| format!("{}.", group.root))
        .collect();
    // In `sfx` every dotted text is a key; elsewhere (ids, paths) only those
    // in a group the hooks already use.
    let ours = |path: &str, key: &str| {
        path.contains("sfx") || roots.iter().any(|root| key.starts_with(root.as_str()))
    };
    let mut files = Vec::new();
    sources(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("src"),
        &mut files,
    );
    assert!(files.len() > 10, "found the files sending cues");
    for (path, text) in files {
        for line in text.lines() {
            let (whole, starts) = keys_in(line);
            for key in whole.into_iter().filter(|key| ours(&path, key)) {
                assert!(
                    keys.contains(&key),
                    "{key} ({path}) is missing from sfx/hooks.rs"
                );
            }
            for start in starts.into_iter().filter(|key| ours(&path, key)) {
                assert!(
                    keys.iter().any(|key| key.starts_with(&start)),
                    "keys starting {start} ({path}) are missing from sfx/hooks.rs"
                );
            }
        }
    }
}

#[test]
fn keys_are_found_in_code_but_not_in_comments_or_file_names() {
    let line = r#"    Some(x) => format!("combat.swing.{}", y), "door.open" // "not.this""#;
    let (whole, starts) = keys_in(line);
    assert_eq!(whole, ["door.open"]);
    assert_eq!(starts, ["combat.swing."]);
    assert_eq!(keys_in(r#"    // "ui.press""#), (Vec::new(), Vec::new()));
    assert_eq!(keys_in(r#"    &["sounds.ron"]"#), (Vec::new(), Vec::new()));
}
