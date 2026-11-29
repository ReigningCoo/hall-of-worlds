use bevy::prelude::*;

use super::bars::Bars;
use super::fade::alpha;
use super::markup::{BELOW, HEIGHT, PROGRESS, STRIDE, TOP};
use super::show::{place_of, slid, stack_of};
use crate::common::{ProgressAsk, ProgressFill};

#[test]
fn the_markup_is_good() {
    PROGRESS.assert_good();
}

fn open(bars: &mut Bars, key: &str, fill: ProgressFill, now: f64) {
    bars.take(ProgressAsk::open(key, key, fill), now, |_| {
        Entity::PLACEHOLDER
    });
}

#[test]
fn one_bar_a_key_opened_at_the_bottom() {
    let mut bars = Bars::default();
    open(&mut bars, "a", ProgressFill::Share(0.5), 0.0);
    open(&mut bars, "b", ProgressFill::timed(0.0, 4.0), 0.0);
    open(&mut bars, "a", ProgressFill::Share(0.75), 1.0);
    let keys: Vec<_> = bars.open.iter().map(|bar| bar.key.as_str()).collect();
    assert_eq!(keys, ["a", "b"], "opening again keeps its place");
    assert_ne!(bars.open[0].id, bars.open[1].id);
    assert_eq!(bars.open[0].share(1.0), 0.75);
    assert_eq!(
        bars.open[1].share(1.0),
        0.25,
        "timed bars fill by themselves"
    );
}

#[test]
fn finishing_fills_and_fades_and_opening_again_brings_it_back() {
    let mut bars = Bars::default();
    open(&mut bars, "a", ProgressFill::Share(0.2), 0.0);
    bars.take(ProgressAsk::Finish("a".into()), 2.0, |_| unreachable!());
    let bar = &bars.open[0];
    assert_eq!((bar.share(2.0), bar.going), (1.0, Some(2.0)));
    assert_eq!(alpha(bar.going, 2.5), 0.5, "half gone in half a second");
    assert_eq!(alpha(bar.going, 4.0), 0.0);
    open(&mut bars, "a", ProgressFill::Share(0.1), 2.5);
    assert_eq!(bars.open[0].going, None);
}

#[test]
fn calling_off_keeps_how_full_it_was() {
    let mut bars = Bars::default();
    open(&mut bars, "a", ProgressFill::timed(0.0, 10.0), 0.0);
    bars.take(ProgressAsk::Cancel("a".into()), 3.0, |_| unreachable!());
    assert!((bars.open[0].share(9.0) - 0.3).abs() < 0.001);
    assert!(bars.open[0].going.is_some());
}

#[test]
fn bars_stack_and_slide_up() {
    assert_eq!(place_of(0), TOP);
    assert_eq!(place_of(2), TOP + 2.0 * STRIDE);
    assert_eq!(stack_of([].into_iter()), 0.0, "no bars take no room");
    assert_eq!(
        stack_of([place_of(0), place_of(1)].into_iter()),
        STRIDE + HEIGHT + BELOW
    );
    let up = slid(place_of(1), place_of(0), 1.0 / 60.0);
    assert!(up < place_of(1) && up > place_of(0), "it slides, not jumps");
    assert_eq!(slid(place_of(0) + 0.1, place_of(0), 0.0), place_of(0));
}
