use super::{Compiled, Stamp};
use std::fs;
use std::time::{Duration, SystemTime};

#[test]
fn a_built_file_is_known_until_it_is_built_again() {
    let target = std::env::temp_dir().join(format!("xtask-compiled-{}", std::process::id()));
    let _ = fs::remove_dir_all(&target);
    fs::create_dir_all(&target).unwrap();
    let built = target.join("a.exe");
    fs::write(&built, "program").unwrap();
    let stamp = Stamp::of(&built).unwrap();

    let mut compiled = Compiled::load(&target);
    assert!(!compiled.is_from(&built, stamp, "sources"), "never noted");
    compiled.note(&built, stamp, "sources");
    compiled.save();

    let compiled = Compiled::load(&target);
    assert!(compiled.is_from(&built, stamp, "sources"), "read back");
    assert!(!compiled.is_from(&built, stamp, "other sources"));

    let file = fs::File::options().write(true).open(&built).unwrap();
    let later = SystemTime::now() + Duration::from_secs(5);
    file.set_modified(later).unwrap();
    let again = Stamp::of(&built).unwrap();
    assert!(!compiled.is_from(&built, again, "sources"), "built again");
    assert!(!again.is_by(SystemTime::now()) && again.is_by(later));
}
