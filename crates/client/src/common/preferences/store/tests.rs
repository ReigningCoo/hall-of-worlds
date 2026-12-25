use super::*;

#[test]
fn an_unreadable_file_is_kept_when_it_is_saved_over() {
    let folder = env::temp_dir().join(format!(
        "hall-of-worlds-preferences-test-{}",
        std::process::id()
    ));
    let file = folder.join("client.ron");
    write_through_new(&file, "from a newer game").unwrap();
    let kept = copy_aside(&file).unwrap();
    write_through_new(&file, "()").unwrap();
    assert_eq!(fs::read_to_string(&file).unwrap(), "()");
    assert_eq!(kept, folder.join("client.unreadable.ron"));
    assert_eq!(fs::read_to_string(&kept).unwrap(), "from a newer game");
    // Nothing half-written is left behind.
    assert_eq!(fs::read_dir(&folder).unwrap().count(), 2);
    let _ = fs::remove_dir_all(&folder);
}
