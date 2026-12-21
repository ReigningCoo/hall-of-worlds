use bevy::prelude::*;

use super::bank::{BankEntry, BankFile, merge, resolve};
use super::place::{REACH, distance_gain, heard_from};
use crate::common::SoundChannel;

fn entry(file: &str) -> BankEntry {
    BankEntry {
        files: vec![file.to_owned()],
        ..BankEntry::default()
    }
}

fn bank(entries: &[(&str, &str)]) -> BankFile {
    let mut bank = BankFile::default();
    for (key, file) in entries {
        bank.sounds.insert((*key).to_owned(), entry(file));
    }
    bank
}

#[test]
fn later_banks_replace_earlier_keys_and_add_their_own() {
    let game = bank(&[("ui.press", "game.ogg"), ("ui.notice", "notice.ogg")]);
    let a_mod = bank(&[("ui.press", "mod.ogg"), ("door.open", "door.ogg")]);
    let merged = merge([game, a_mod]);
    assert_eq!(merged.sounds.len(), 3);
    assert_eq!(merged.sounds["ui.press"].files, ["mod.ogg"]);
    assert_eq!(merged.sounds["ui.notice"].files, ["notice.ogg"]);
}

#[test]
fn a_key_falls_back_to_its_parents() {
    let bank = bank(&[("combat.hit", "hit.ogg"), ("combat.hit.cut", "cut.ogg")]);
    let found = |key: &str| resolve(&bank, key).map(|(key, _)| key);
    assert_eq!(found("combat.hit.cut.metal"), Some("combat.hit.cut"));
    assert_eq!(found("combat.hit.blunt"), Some("combat.hit"));
    assert_eq!(found("combat.hit"), Some("combat.hit"));
    assert_eq!(found("combat"), None);
    assert_eq!(found("door.open"), None);
}

#[test]
fn an_entry_with_no_files_falls_back_too() {
    let mut bank = bank(&[("ui", "ui.ogg")]);
    bank.sounds.insert("ui.press".into(), BankEntry::default());
    assert_eq!(resolve(&bank, "ui.press").map(|(key, _)| key), Some("ui"));
}

#[test]
fn banks_read_from_ron_with_defaults() {
    let text = r#"(sounds: {
        "ui.press": (files: ["a.ogg", "b.ogg"], gain: 0.5, channel: Interface),
    })"#;
    let bank: BankFile = ron::from_str(text).unwrap();
    let press = &bank.sounds["ui.press"];
    assert_eq!(press.files.len(), 2);
    assert_eq!(press.gain, 0.5);
    assert_eq!(press.pitch, 0.0);
    assert_eq!(press.channel, SoundChannel::Interface);
    assert!(!press.looped);
}

#[test]
fn the_games_bank_reads_and_names_files_that_exist() {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/");
    let text = std::fs::read_to_string(format!("{root}sounds/banks/game.sounds.ron")).unwrap();
    let bank: BankFile = ron::from_str(&text).unwrap();
    for (key, entry) in &bank.sounds {
        for file in &entry.files {
            let path = format!("{root}{file}");
            assert!(
                std::path::Path::new(&path).exists(),
                "{key}: {file} is missing"
            );
        }
    }
}

#[test]
fn sounds_fade_with_distance() {
    assert_eq!(distance_gain(0.0), 1.0);
    assert!(distance_gain(10.0) < 1.0 && distance_gain(10.0) > 0.0);
    assert_eq!(distance_gain(REACH), 0.0);
    assert_eq!(distance_gain(REACH * 2.0), 0.0);
}

#[test]
fn sounds_come_from_their_side_of_the_screen() {
    // Unturned, east is right and north is up the screen (forward, −z).
    assert!((heard_from(Vec2::new(5.0, 0.0), 0.0) - Vec3::X).length() < 1e-5);
    assert!((heard_from(Vec2::new(0.0, -5.0), 0.0) - Vec3::NEG_Z).length() < 1e-5);
    // Turned a quarter clockwise, east is up the screen.
    let quarter = std::f32::consts::FRAC_PI_2;
    assert!((heard_from(Vec2::new(5.0, 0.0), quarter) - Vec3::NEG_Z).length() < 1e-5);
    // Where the player stands: straight ahead.
    assert_eq!(heard_from(Vec2::ZERO, 0.0), Vec3::NEG_Z);
}
