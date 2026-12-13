//! Replays to watch a bout by: a text file with the field drawn every half
//! second (a letter per mob, a digit per bot) and who each is, what it means
//! to do and how hurt, plus a log of every change of mind and death.

use std::fmt::Write as _;

use super::bout::Bout;
use super::fitness::Score;
use super::frame::Frame;
use crate::entities::arena_view::{Intention, MobView};

/// A picture every this many ticks.
const EVERY: usize = 10;

/// `bout` and its `score` as a replay.
pub(super) fn replay(bout: &Bout, score: &Score) -> String {
    let mut text = String::new();
    let _ = writeln!(
        text,
        "{} seed {}: {} after {:.1} s\nscore {} (nature {}, challenge {}, readable {}, penalty {})\n",
        bout.scenario.name,
        bout.seed,
        bout.ended.name(),
        bout.frames.len() as f32 / 20.0,
        score.total,
        score.nature,
        score.challenge,
        score.readable,
        score.penalty,
    );
    let _ = writeln!(
        text,
        "mobs are letters (capital: tested), bots digits, # can't be walked\n"
    );
    text.push_str(&events(bout));
    for (n, frame) in bout.frames.iter().enumerate() {
        if n % EVERY == 0 || n + 1 == bout.frames.len() {
            text.push_str(&picture(bout, frame));
        }
    }
    text
}

/// Every change of mind and death, a line each.
fn events(bout: &Bout) -> String {
    let mut text = String::from("events:\n");
    for pair in bout.frames.windows(2) {
        let (was, now) = (&pair[0], &pair[1]);
        let seconds = now.tick.saturating_sub(bout.frames[0].tick) as f32 / 20.0;
        for mob in &was.mobs {
            match now.mob(mob.id) {
                None => _ = writeln!(text, "{seconds:6.1}s {} dies", who(bout, mob)),
                Some(later) if later.doing != mob.doing && later.doing.is_some() => {
                    let to = intention(later.doing);
                    _ = writeln!(text, "{seconds:6.1}s {} -> {to}", who(bout, mob));
                }
                Some(_) => {}
            }
        }
        for (n, bot) in now.bots.iter().enumerate() {
            if was.bots[n].on.is_some() && bot.on.is_none() {
                _ = writeln!(
                    text,
                    "{seconds:6.1}s bot {n} ({}) falls",
                    bout.scenario.bots[n].name()
                );
            }
        }
    }
    text.push('\n');
    text
}

/// The field at `frame`, with a key.
fn picture(bout: &Bout, frame: &Frame) -> String {
    let field = bout.field;
    let mut rows: Vec<Vec<char>> = (bout.ground.iter())
        .map(|row| {
            row.iter()
                .map(|&walk| if walk { '.' } else { '#' })
                .collect()
        })
        .collect();
    let mut put = |at: (i64, i64), mark: char| {
        let (x, y) = (at.0 - field.x, at.1 - field.y);
        if (0..field.side).contains(&x) && (0..field.side).contains(&y) {
            rows[y as usize][x as usize] = mark;
        }
    };
    let mut key = String::new();
    for mob in &frame.mobs {
        let mark = mark_of(bout, mob);
        put(mob.position, mark);
        let doing = intention(mob.doing);
        let _ = writeln!(key, "  {mark} {:?} {}‰ {doing}", mob.kind, mob.health);
    }
    for (n, bot) in frame.bots.iter().enumerate() {
        if let Some((_, at)) = bot.on {
            put(at, char::from_digit(n as u32 % 10, 10).unwrap_or('?'));
            let style = bout.scenario.bots[n].name();
            let _ = writeln!(key, "  {n} {style} {}‰ mana {}‰", bot.health, bot.mana);
        }
    }
    let seconds = frame.tick.saturating_sub(bout.frames[0].tick) as f32 / 20.0;
    let mut text = format!("--- {seconds:.1} s\n");
    for row in rows {
        text.extend(row);
        text.push('\n');
    }
    text + &key + "\n"
}

/// A mob's letter, by where it first stood in the list: capitals for those
/// tested.
fn mark_of(bout: &Bout, mob: &MobView) -> char {
    let first = bout.frames.first().map_or(&[][..], |frame| &frame.mobs[..]);
    let n = first.iter().position(|was| was.id == mob.id).unwrap_or(25);
    let base = if bout.tested.contains(&mob.id) {
        b'A'
    } else {
        b'a'
    };
    char::from(base + (n % 26) as u8)
}

fn who(bout: &Bout, mob: &MobView) -> String {
    format!("{} {:?}", mark_of(bout, mob), mob.kind)
}

fn intention(doing: Option<Intention>) -> String {
    doing.map_or("at rest".into(), |doing| format!("{doing:?}"))
}
