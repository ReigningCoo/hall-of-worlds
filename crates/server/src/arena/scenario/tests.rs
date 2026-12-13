use super::*;

#[test]
fn every_brain_has_scenes_each_testing_someone() {
    for brain in Brain::ALL {
        assert!(!of(brain).is_empty(), "{}", brain.name());
    }
    for scene in all() {
        assert!(
            scene.mobs.iter().any(|group| group.tested),
            "{}",
            scene.name
        );
        assert!(!scene.bots.is_empty(), "{}", scene.name);
        assert_eq!(named(scene.name).as_ref(), Some(&scene));
    }
}

#[test]
fn fair_scenes_have_someone_fighting() {
    for scene in all().into_iter().filter(|scene| scene.fair) {
        assert!(
            scene.bots.iter().any(|&style| style != Watcher),
            "{}",
            scene.name
        );
    }
}
