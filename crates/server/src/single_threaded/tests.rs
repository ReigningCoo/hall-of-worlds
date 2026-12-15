use std::sync::{Arc, Mutex};
use std::thread::{self, ThreadId};

use bevy::prelude::*;

use super::SingleThreadedPlugin;

/// Every system in every schedule runs on the thread that updates the app.
#[test]
fn every_schedule_runs_on_the_apps_thread() {
    let seen: Arc<Mutex<Vec<ThreadId>>> = Arc::default();
    let mut app = App::new();
    app.add_plugins(MinimalPlugins);
    for _ in 0..8 {
        let first = seen.clone();
        let pre = seen.clone();
        let post = seen.clone();
        let last = seen.clone();
        app.add_systems(First, move || {
            first.lock().unwrap().push(thread::current().id())
        })
        .add_systems(PreUpdate, move || {
            pre.lock().unwrap().push(thread::current().id())
        })
        .add_systems(PostUpdate, move || {
            post.lock().unwrap().push(thread::current().id())
        })
        .add_systems(Last, move || {
            last.lock().unwrap().push(thread::current().id())
        });
    }
    app.add_plugins(SingleThreadedPlugin);
    app.finish();
    app.cleanup();
    for _ in 0..4 {
        app.update();
    }
    let here = thread::current().id();
    let seen = seen.lock().unwrap();
    assert_eq!(seen.len(), 4 * 8 * 4);
    assert!(seen.iter().all(|id| *id == here));
}
