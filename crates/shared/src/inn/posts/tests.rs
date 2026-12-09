use super::super::spots::BAR_GAP;
use super::super::{GROUND, level, seats};
use super::*;

fn floor() -> Level {
    level(GROUND).expect("ground floor").level
}

fn everyone(posts: &StaffPosts) -> Vec<Post> {
    let lists = [
        &posts.stations,
        &posts.worktables,
        &posts.stores,
        &posts.bar,
        &posts.racks,
        &posts.kitchen,
        &posts.bar_end,
        &posts.cleaners,
    ];
    let mut all: Vec<Post> = lists.into_iter().flatten().copied().collect();
    all.extend(posts.corners.iter().flatten().copied());
    all
}

#[test]
fn every_post_is_free_floor_beside_what_it_faces() {
    let floor = floor();
    for post in everyone(&staff_posts()) {
        assert!(free(&floor, post.at), "{post:?}");
        let (dx, dy) = (post.faces.0 - post.at.0, post.faces.1 - post.at.1);
        assert!(
            dx.abs() <= 1 && dy.abs() <= 1 && (dx, dy) != (0, 0),
            "{post:?}"
        );
    }
}

#[test]
fn there_are_enough_posts_for_the_staff() {
    let posts = staff_posts();
    assert!(posts.stations.len() >= 6, "{:?}", posts.stations);
    assert!(!posts.worktables.is_empty());
    assert!(!posts.stores.is_empty());
    assert!(posts.bar.len() >= 15, "{:?}", posts.bar);
    assert!(posts.racks.len() >= 10, "{:?}", posts.racks);
    assert!(posts.kitchen.len() >= 2);
    assert!(posts.bar_end.len() >= 2);
    assert!(posts.cleaners.len() >= 2, "{:?}", posts.cleaners);
}

#[test]
fn cooks_stand_in_the_kitchen_and_bar_staff_behind_the_bar() {
    let posts = staff_posts();
    let kitchen = (super::super::rooms(GROUND).into_iter())
        .find(|room| room.kind == RoomKind::Kitchen)
        .expect("a kitchen");
    let kitchen_posts = [
        &posts.stations,
        &posts.worktables,
        &posts.stores,
        &posts.kitchen,
    ];
    for post in kitchen_posts.into_iter().flatten() {
        assert!(kitchen.contains(post.at.0, post.at.1), "{post:?}");
    }
    for post in posts.bar.iter().chain(&posts.racks) {
        assert!(BAR_GAP.contains(post.at.0, post.at.1), "{post:?}");
    }
}

#[test]
fn most_tables_have_a_corner_for_a_waiter() {
    let posts = staff_posts();
    assert_eq!(
        posts.corners.len(),
        seats().iter().map(|s| s.table + 1).max().unwrap()
    );
    let with = posts.corners.iter().filter(|c| !c.is_empty()).count();
    assert!(
        with * 4 >= posts.corners.len() * 3,
        "{with} of {}",
        posts.corners.len()
    );
}

#[test]
fn cleaners_wait_in_the_brewing_room() {
    let posts = staff_posts();
    let brewing = (super::super::rooms(GROUND).into_iter())
        .find(|room| room.kind == RoomKind::Brewing)
        .expect("a brewing room");
    for post in &posts.cleaners {
        assert!(brewing.contains(post.at.0, post.at.1), "{post:?}");
    }
}
