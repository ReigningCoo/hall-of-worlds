use super::describe;
use std::fs;

#[test]
fn each_of_cargos_files_is_in_it() {
    let root = std::env::temp_dir().join(format!("xtask-surroundings-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(root.join(".cargo")).unwrap();
    let files = [
        "Cargo.toml",
        "Cargo.lock",
        "rust-toolchain.toml",
        ".cargo/config.toml",
    ];
    for file in files {
        fs::write(root.join(file), "# one\n").unwrap();
    }
    let before = describe(&root).unwrap();
    assert!(before.contains("rustc "), "the compiler: {before}");
    assert_eq!(describe(&root).unwrap(), before);
    for file in files {
        fs::write(root.join(file), "# two\n").unwrap();
        assert_ne!(describe(&root).unwrap(), before, "{file}");
        fs::write(root.join(file), "# one\n").unwrap();
    }

    fs::write(root.join(".cargo/config.toml"), "include = \"a.toml\"\n").unwrap();
    assert!(describe(&root).is_err(), "settings from elsewhere");
    fs::remove_file(root.join(".cargo/config.toml")).unwrap();
    fs::remove_file(root.join("Cargo.lock")).unwrap();
    assert!(describe(&root).is_err(), "no Cargo.lock");
}
