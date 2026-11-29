//! `client.progress`: opens, fills, finishes or calls off a test bar, as any
//! module would, and tells the bars showing, for checking them by screenshot.
//! See `docs/context/debug-api.md`.

use bevy::prelude::*;
use serde::Deserialize;
use server::debug_api::{AddDebugMethod, BrpResult, Value, json, params};

use super::bars::Bars;
use crate::common::{ProgressAsk, ProgressFill, ProgressStack};

pub(super) fn add(app: &mut App) {
    app.add_debug_method("client.progress", progress);
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Params {
    /// Which bar (`"test"` if not given).
    key: Option<String>,
    /// Opens it (or changes it) with these words...
    text: Option<String>,
    /// ...filling by itself over this many seconds, else `share` full.
    seconds: Option<f64>,
    share: Option<f32>,
    #[serde(default)]
    finish: bool,
    #[serde(default)]
    cancel: bool,
}

/// `client.progress {key?, text?, seconds?, share?, finish?, cancel?}`: with
/// `text`, opens the bar (timed by `seconds`, else `share` full, 0 if not
/// given); with only `share`, fills it; `finish` or `cancel` ends it. Answers
/// the bars as they were before this (`key`, `text`, `share`, `going`, `top`)
/// and the room they take (`stack`).
fn progress(
    In(request): In<Option<Value>>,
    time: Res<Time>,
    bars: Res<Bars>,
    stack: Res<ProgressStack>,
    mut asks: MessageWriter<ProgressAsk>,
) -> BrpResult {
    let asked: Params = params(request)?;
    let key = asked.key.unwrap_or_else(|| "test".to_owned());
    let now = time.elapsed_secs_f64();
    if let Some(text) = asked.text {
        let fill = match asked.seconds {
            Some(seconds) => ProgressFill::timed(now, seconds),
            None => ProgressFill::Share(asked.share.unwrap_or(0.0)),
        };
        asks.write(ProgressAsk::open(&key, text, fill));
    } else if let Some(share) = asked.share {
        asks.write(ProgressAsk::Fill {
            key: key.clone(),
            share,
        });
    }
    if asked.finish {
        asks.write(ProgressAsk::Finish(key));
    } else if asked.cancel {
        asks.write(ProgressAsk::Cancel(key));
    }
    let shown: Vec<_> = (bars.open.iter())
        .map(|bar| {
            json!({
                "key": bar.key,
                "text": bar.text,
                "share": bar.share(now),
                "going": bar.going.is_some(),
                "top": bar.top,
            })
        })
        .collect();
    Ok(json!({ "bars": shown, "stack": stack.0 }))
}
