//! The page providers send players back to (`CALLBACK_PATH`), on the network
//! thread. A login that worked is kept under a receipt (`receipts`), which
//! the browser takes to the game on its own device, for that game to finish
//! the login with; one that didn't is told to the game that began it.

use axum::extract::RawQuery;
use axum::http::{HeaderName, StatusCode, header};
use axum::response::{Html, IntoResponse, Response};
use shared::protocol::{APP_SCHEME, ComeBack, LoginReceipt, receipt_key};

use super::{Finished, Logins, TurnedDown};

/// Receipts are for this browser and this visit only: never kept in a cache
/// or named to the next page.
const PRIVATE: [(HeaderName, &str); 2] = [
    (header::CACHE_CONTROL, "no-store"),
    (header::REFERRER_POLICY, "no-referrer"),
];

/// Answers a player coming back from a provider.
pub(super) async fn came_back(logins: Logins, query: RawQuery) -> Response {
    let mut state = None;
    let mut code = None;
    let mut refused = None;
    for (key, value) in url::form_urlencoded::parse(query.0.unwrap_or_default().as_bytes()) {
        match &*key {
            "state" => state = Some(value.into_owned()),
            "code" => code = Some(value.into_owned()),
            "error" => refused = Some(value.into_owned()),
            _ => {}
        }
    }
    let found = state.and_then(|state| Some((logins.take(&state)?, state)));
    let Some((waiting, state)) = found else {
        return page(
            StatusCode::BAD_REQUEST,
            "This login has run out or was already used. Go back to the game to try again.",
            "",
        );
    };
    let provider = &logins.0.providers[waiting.provider];
    let proved = match (code, refused) {
        (Some(code), None) => {
            let callback = &logins.0.callback;
            provider
                .prove(&logins.0.http, callback, &code, &waiting.verifier)
                .await
        }
        (_, Some(refused)) => Err(format!("the provider said {refused:?}")),
        (None, None) => Err("the provider sent no code".into()),
    };
    let receipt = proved.and_then(|proved| {
        logins.keep(Finished {
            state: state.clone(),
            provider: provider.name.clone(),
            link: waiting.link,
            proved,
        })
    });
    match receipt {
        Ok(receipt) => to_the_game(waiting.back, &state, &receipt),
        Err(reason) => {
            let said =
                format!("Logging in didn't work: {reason}. Go back to the game to try again.");
            logins.turn_down(TurnedDown {
                state,
                provider: provider.name.clone(),
                link: waiting.link,
                reason,
            });
            page(StatusCode::BAD_REQUEST, &said, "")
        }
    }
}

/// Sends the browser to the game on its own device with the receipt. `state`
/// and the receipt are both this server's own text, safe in an address and in
/// a script.
fn to_the_game(back: ComeBack, state: &str, receipt: &LoginReceipt) -> Response {
    let receipt = receipt.to_hex();
    let address = match back {
        ComeBack::Loopback { port } => format!("http://127.0.0.1:{port}/login"),
        ComeBack::App => {
            // Some browsers only open an app when the player taps, so there
            // is a link as well as going there at once.
            let address = format!("{APP_SCHEME}://login?state={state}&receipt={receipt}");
            let link = format!(
                "<p><a href=\"{address}\">Back to the game</a></p>\
                 <script>location.replace(\"{address}\");</script>"
            );
            return page(
                StatusCode::OK,
                "Nearly there: go back to the game in the next minute to finish.",
                &link,
            );
        }
        ComeBack::Page => {
            let key = receipt_key(state);
            // Taken away again if the game never comes for it. A tab a page
            // opened may close itself, which goes back to the game's.
            let script = format!(
                "<script>localStorage.setItem(\"{key}\", \"{receipt}\");\
                 setTimeout(() => localStorage.removeItem(\"{key}\"), 60000);\
                 window.close();</script>"
            );
            return page(
                StatusCode::OK,
                "Nearly there: go back to the game's own tab in the next minute to finish. \
                 You can close this one.",
                &script,
            );
        }
    };
    let address = format!("{address}?state={state}&receipt={receipt}");
    (
        StatusCode::SEE_OTHER,
        PRIVATE,
        [(header::LOCATION, address)],
    )
        .into_response()
}

/// A plain page saying what happened, with `end` (markup) after it.
fn page(status: StatusCode, said: &str, end: &str) -> Response {
    let said = said
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;");
    let page = format!(
        "<!doctype html><html lang=\"en\"><head><meta charset=\"utf-8\">\
         <meta name=\"viewport\" content=\"width=device-width\">\
         <title>Hall of Worlds</title></head>\
         <body style=\"font-family: sans-serif; margin: 3em auto; max-width: 30em\">\
         <h1>Hall of Worlds</h1><p>{said}</p>{end}</body></html>"
    );
    (status, PRIVATE, Html(page)).into_response()
}
