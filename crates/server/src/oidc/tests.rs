use std::net::TcpListener;
use std::sync::{Arc, Mutex};
use std::thread;

use axum::Router;
use axum::extract::Path;
use axum::extract::RawQuery;
use axum::http::{HeaderMap, StatusCode, header};
use axum::routing::{get, post};
use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use ring::digest::{SHA256, digest};
use serde_json::json;
use shared::protocol::{ComeBack, LoginMethod, LoginReceipt, receipt_key};

use super::config::{ProviderSettings, callback_from, providers_from, secure_enough};
use super::discord::DiscordSettings;
use super::provider::verified_email;
use super::*;
use crate::storage::tests::TestFolder;

/// A provider on this machine: only `good` and `unverified` codes work, and
/// it keeps the PKCE verifiers it was given.
pub(crate) struct FakeProvider {
    pub base: String,
    pub(super) verifiers: Arc<Mutex<Vec<String>>>,
}

const FAKE_SECRET: &str = "fake secret";

/// The fake's Discord server, which its bot ("bot-token") is on: Nelly (the
/// user of code "good") with Discord roles 111 and 222, Kit (code "kit") with
/// none; Rob (code "other") isn't on it.
pub(crate) const FAKE_SERVER: u64 = 613425648685547541;

impl FakeProvider {
    pub(crate) fn start() -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let base = format!("http://127.0.0.1:{}", listener.local_addr().unwrap().port());
        let verifiers = Arc::<Mutex<Vec<String>>>::default();
        let routes = fake_routes(&base, verifiers.clone());
        thread::spawn(move || {
            let runtime = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .unwrap();
            runtime.block_on(async move {
                listener.set_nonblocking(true).unwrap();
                let listener = tokio::net::TcpListener::from_std(listener).unwrap();
                axum::serve(listener, routes).await.unwrap();
            });
        });
        Self { base, verifiers }
    }

    pub(crate) fn settings(&self) -> ProviderSettings {
        ProviderSettings {
            name: "fake".into(),
            label: "Fake".into(),
            issuer: self.base.clone(),
            client_id: "fake id".into(),
            client_secret: FAKE_SECRET.into(),
        }
    }

    /// Logins through this provider, hashing addresses with `secret`.
    pub(crate) fn logins(&self, secret: &str) -> Logins {
        let callback = "http://localhost:24690/login/callback".to_owned();
        let setup = Setup {
            oidc: vec![self.settings()],
            ..Setup::default()
        };
        Logins::start(setup, callback, LoginSecret::new(secret)).unwrap()
    }

    /// Discord as this fake plays it, with an invitation.
    pub(crate) fn discord(&self) -> DiscordSettings {
        DiscordSettings {
            client_id: "discord id".into(),
            client_secret: FAKE_SECRET.into(),
            invite: Some("https://discord.example.com/invite".into()),
            site: self.base.clone(),
        }
    }

    /// As `discord_logins` (with the fake OIDC provider too), and players
    /// required on the fake's Discord server `FAKE_SERVER`, asked by its bot.
    pub(crate) fn member_logins(&self, secret: &str) -> Logins {
        self.member_logins_with(secret, &self.base, FAKE_SERVER, "bot-token")
    }

    /// As `member_logins`, with Discord at `site`, and this Discord server
    /// and bot token.
    pub(crate) fn member_logins_with(
        &self,
        secret: &str,
        site: &str,
        server: u64,
        bot_token: &str,
    ) -> Logins {
        let callback = "http://localhost:24690/login/callback".to_owned();
        let setup = Setup {
            oidc: vec![self.settings()],
            discord: Some(DiscordSettings {
                site: site.into(),
                ..self.discord()
            }),
            discord_only: false,
            member: Some(super::member::MemberSettings {
                server,
                bot_token: bot_token.into(),
            }),
        };
        Logins::start(setup, callback, LoginSecret::new(secret)).unwrap()
    }

    /// Logins through Discord as this fake plays it, alone if `only`.
    pub(crate) fn discord_logins(&self, secret: &str, only: bool) -> Logins {
        let callback = "http://localhost:24690/login/callback".to_owned();
        let setup = Setup {
            oidc: if only { vec![] } else { vec![self.settings()] },
            discord: Some(self.discord()),
            discord_only: only,
            member: None,
        };
        Logins::start(setup, callback, LoginSecret::new(secret)).unwrap()
    }
}

fn fake_routes(base: &str, verifiers: Arc<Mutex<Vec<String>>>) -> Router {
    let discovery = json!({
        "issuer": base,
        "authorization_endpoint": format!("{base}/authorize"),
        "token_endpoint": format!("{base}/token"),
        "userinfo_endpoint": format!("{base}/userinfo"),
    })
    .to_string();
    Router::new()
        .route(
            "/.well-known/openid-configuration",
            get(move || async move { answer(StatusCode::OK, serde_json::from_str(&discovery).unwrap()) }),
        )
        .route("/token", post({
            let verifiers = verifiers.clone();
            move |body: String| token(verifiers.clone(), body)
        }))
        .route("/api/oauth2/token", post(move |body: String| token(verifiers.clone(), body)))
        .route(
            "/api/users/@me",
            get(|headers: HeaderMap| async move {
                match bearer(&headers) {
                    "Bearer token-good" => {
                        answer(StatusCode::OK, json!({"id": "80351110224678912", "username": "nelly"}))
                    }
                    "Bearer token-noid" => answer(StatusCode::OK, json!({"username": "nelly"})),
                    "Bearer token-other" => answer(StatusCode::OK, json!({"id": "41771983423143937", "username": "rob"})),
                    "Bearer token-kit" => answer(StatusCode::OK, json!({"id": "55555555555555555", "username": "kit"})),
                    _ => answer(StatusCode::UNAUTHORIZED, json!({})),
                }
            }),
        )
        .route(
            "/api/v10/guilds/{server}/members/{user}",
            get(|headers: HeaderMap, Path((server, user)): Path<(u64, String)>| async move {
                if bearer(&headers) != "Bot bot-token" {
                    return answer(StatusCode::UNAUTHORIZED, json!({"code": 0}));
                }
                if server != FAKE_SERVER {
                    return answer(StatusCode::NOT_FOUND, json!({"code": 10004}));
                }
                match user.as_str() {
                    "80351110224678912" => answer(StatusCode::OK, json!({"roles": ["111", "222"]})),
                    "55555555555555555" => answer(StatusCode::OK, json!({"roles": []})),
                    _ => answer(StatusCode::NOT_FOUND, json!({"code": 10007})),
                }
            }),
        )
        .route(
            "/userinfo",
            get(|headers: HeaderMap| async move {
                let verified = match bearer(&headers) {
                    "Bearer token-good" => true,
                    "Bearer token-unverified" => false,
                    _ => return answer(StatusCode::UNAUTHORIZED, json!({})),
                };
                answer(
                    StatusCode::OK,
                    json!({"sub": "1", "email": " Someone@Example.com", "email_verified": verified}),
                )
            }),
        )
}

/// The authorisation header's value.
fn bearer(headers: &HeaderMap) -> &str {
    headers
        .get(header::AUTHORIZATION)
        .and_then(|value| value.to_str().ok())
        .unwrap_or_default()
}

type Answer = (StatusCode, [(header::HeaderName, &'static str); 1], String);

/// The token endpoint: a token named for the code, given the fake's secret.
async fn token(verifiers: Arc<Mutex<Vec<String>>>, body: String) -> Answer {
    let form: Vec<(String, String)> = url::form_urlencoded::parse(body.as_bytes())
        .into_owned()
        .collect();
    let field = |name: &str| {
        form.iter()
            .find(|(key, _)| key == name)
            .map(|(_, value)| value.clone())
            .unwrap_or_default()
    };
    verifiers.lock().unwrap().push(field("code_verifier"));
    if field("client_secret") != FAKE_SECRET || field("grant_type") != "authorization_code" {
        return answer(StatusCode::UNAUTHORIZED, json!({"error": "invalid_client"}));
    }
    let token = format!("token-{}", field("code"));
    answer(
        StatusCode::OK,
        json!({"access_token": token, "token_type": "Bearer"}),
    )
}

/// A JSON answer.
fn answer(status: StatusCode, body: serde_json::Value) -> Answer {
    (
        status,
        [(header::CONTENT_TYPE, "application/json")],
        body.to_string(),
    )
}

/// How the games in tests are reached (`ComeBack`).
pub(crate) const BACK: ComeBack = ComeBack::Loopback { port: 4321 };

/// What the browser is given on coming back from a provider.
pub(crate) struct CameBack {
    pub status: StatusCode,
    pub headers: HeaderMap,
    pub page: String,
}

impl CameBack {
    /// The receipt in the address it is sent on to, if it is.
    pub(crate) fn receipt(&self) -> Option<LoginReceipt> {
        let address = self.headers.get(header::LOCATION)?.to_str().unwrap();
        let url = url::Url::parse(address).unwrap();
        let found = url.query_pairs().find(|(key, _)| key == "receipt")?.1;
        LoginReceipt::from_hex(&found)
    }
}

/// A player coming back from the provider's page `url` with `code`, as the
/// browser would.
pub(crate) fn come_back(logins: &Logins, url: &str, code: &str) -> CameBack {
    let url = url::Url::parse(url).unwrap();
    let state = url.query_pairs().find(|(key, _)| key == "state").unwrap().1;
    come_back_with(logins, &format!("state={state}&code={code}"))
}

pub(super) fn come_back_with(logins: &Logins, query: &str) -> CameBack {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();
    let query = RawQuery(Some(query.to_owned()));
    runtime.block_on(async {
        let answer = callback::came_back(logins.clone(), query).await;
        let (parts, body) = answer.into_parts();
        let body = axum::body::to_bytes(body, 10_000).await.unwrap();
        CameBack {
            status: parts.status,
            headers: parts.headers,
            page: String::from_utf8(body.to_vec()).unwrap(),
        }
    })
}

pub(super) fn variables(pairs: &[(&str, &str)]) -> Vec<(String, String)> {
    let pairs = pairs.iter();
    pairs
        .map(|(key, value)| (key.to_string(), value.to_string()))
        .collect()
}

#[test]
fn google_needs_only_its_client_id_and_secret() {
    let (providers, warnings) = providers_from(&variables(&[
        ("HOW_OIDC_GOOGLE_CLIENT_ID", "id"),
        ("HOW_OIDC_GOOGLE_CLIENT_SECRET", " secret "),
        ("PATH", "x"),
    ]));
    assert!(warnings.is_empty(), "{warnings:?}");
    assert_eq!(
        providers,
        [ProviderSettings {
            name: "google".into(),
            label: "Google".into(),
            issuer: "https://accounts.google.com".into(),
            client_id: "id".into(),
            client_secret: "secret".into(),
        }]
    );
}

#[test]
fn other_providers_need_an_issuer_and_are_named_by_their_variables() {
    let (providers, warnings) = providers_from(&variables(&[
        ("HOW_OIDC_TINYAUTH_CLIENT_ID", "id"),
        ("HOW_OIDC_TINYAUTH_CLIENT_SECRET", "secret"),
        ("HOW_OIDC_TINYAUTH_ISSUER", "https://auth.example.com"),
        ("HOW_OIDC_NOISSUER_CLIENT_ID", "id"),
        ("HOW_OIDC_NOISSUER_CLIENT_SECRET", "secret"),
        ("HOW_OIDC_NOSECRET_CLIENT_ID", "id"),
        ("HOW_OIDC_PLAIN_CLIENT_ID", "id"),
        ("HOW_OIDC_PLAIN_CLIENT_SECRET", "secret"),
        ("HOW_OIDC_PLAIN_ISSUER", "http://auth.example.com"),
        ("HOW_OIDC_LABELLED_CLIENT_ID", "id"),
        ("HOW_OIDC_LABELLED_CLIENT_SECRET", "secret"),
        ("HOW_OIDC_LABELLED_ISSUER", "http://localhost:8080/"),
        ("HOW_OIDC_LABELLED_LABEL", "Our Logins"),
    ]));
    let named: Vec<(&str, &str)> = providers
        .iter()
        .map(|p| (p.name.as_str(), p.label.as_str()))
        .collect();
    assert_eq!(
        named,
        [("labelled", "Our Logins"), ("tinyauth", "Tinyauth")]
    );
    assert_eq!(warnings.len(), 3, "{warnings:?}");
    assert!(
        warnings
            .iter()
            .all(|warning| warning.contains("logins are off"))
    );
}

#[test]
fn players_are_sent_back_to_the_login_address_or_the_lets_encrypt_domain() {
    let back = callback_from(Some("https://game.example.com/"), Some("other.example.com"));
    assert_eq!(back.unwrap(), "https://game.example.com/login/callback");
    let back = callback_from(None, Some("game.example.com"));
    assert_eq!(back.unwrap(), "https://game.example.com/login/callback");
    assert!(callback_from(None, None).is_err());
    assert!(callback_from(Some("http://game.example.com"), None).is_err());
    assert!(secure_enough("http://127.0.0.1:24690").is_ok());
    assert!(secure_enough("ftp://example.com").is_err());
    assert!(secure_enough("not an address").is_err());
}

#[test]
fn the_login_secret_is_made_once_or_taken_from_the_environment_and_kept() {
    let folder = TestFolder::new();
    let key = |secret: &LoginSecret| secret.email_key("a@example.com");
    let made = LoginSecret::load(&folder.0, None).unwrap();
    assert_eq!(
        key(&LoginSecret::load(&folder.0, None).unwrap()),
        key(&made)
    );
    // Another secret now would lose every account.
    assert!(LoginSecret::load(&folder.0, Some("another")).is_err());

    let folder = TestFolder::new();
    let given = LoginSecret::load(&folder.0, Some(" shared ")).unwrap();
    assert_eq!(key(&given), key(&LoginSecret::new("shared")));
    assert_eq!(
        key(&LoginSecret::load(&folder.0, None).unwrap()),
        key(&given)
    );
    assert!(LoginSecret::load(&folder.0, Some("shared")).is_ok());
}

#[test]
fn an_address_has_one_key_however_it_is_written_and_another_per_secret() {
    let secret = LoginSecret::new("one");
    let key = secret.email_key("someone@example.com");
    assert_eq!(secret.email_key(" Someone@Example.COM "), key);
    assert_ne!(secret.email_key("someone.else@example.com"), key);
    assert_ne!(
        LoginSecret::new("two").email_key("someone@example.com"),
        key
    );
}

#[test]
fn only_a_verified_address_is_taken() {
    let email = |info| verified_email(&info);
    let address = json!({"email": "a@example.com", "email_verified": true});
    assert_eq!(email(address).unwrap(), "a@example.com");
    let as_text = json!({"email": "a@example.com", "email_verified": "true"});
    assert_eq!(email(as_text).unwrap(), "a@example.com");
    assert!(email(json!({"email": "a@example.com", "email_verified": false})).is_err());
    assert!(email(json!({"email": "a@example.com"})).is_err());
    assert!(email(json!({"email_verified": true})).is_err());
}

#[test]
fn a_login_goes_through_the_providers_page_and_comes_back_with_the_address() {
    let provider = FakeProvider::start();
    let logins = provider.logins("secret");
    assert_eq!(
        logins.methods(),
        [LoginMethod::Provider {
            name: "fake".into(),
            label: "Fake".into()
        }]
    );
    assert!(logins.begin("google", BACK).is_err());
    let Begun { state, url: page } = logins.begin("fake", BACK).unwrap();
    let url = url::Url::parse(&page).unwrap();
    assert!(page.starts_with(&format!("{}/authorize?", provider.base)));
    let asked = |name: &str| {
        let found = url.query_pairs().find(|(key, _)| key == name);
        found.map(|(_, value)| value.into_owned())
    };
    assert_eq!(asked("client_id").as_deref(), Some("fake id"));
    assert_eq!(asked("scope").as_deref(), Some("openid email"));
    assert_eq!(asked("state"), Some(state.clone()));
    assert_eq!(
        asked("redirect_uri").as_deref(),
        Some("http://localhost:24690/login/callback")
    );
    assert_eq!(asked("code_challenge_method").as_deref(), Some("S256"));

    let back = come_back(&logins, &page, "good");
    assert_eq!(back.status, StatusCode::SEE_OTHER);
    let finished = logins.redeem(&back.receipt().unwrap(), &state).unwrap();
    assert_eq!(finished.state, state);
    assert_eq!(finished.provider, "fake");
    let Proved::Email(email) = &finished.proved else {
        panic!("{:?}", finished.proved);
    };
    assert_eq!(email, " Someone@Example.com");
    // The PKCE verifier sent is the one the challenge was made from.
    let verifier = provider.verifiers.lock().unwrap()[0].clone();
    let challenge = URL_SAFE_NO_PAD.encode(digest(&SHA256, verifier.as_bytes()));
    assert_eq!(asked("code_challenge"), Some(challenge));

    // A state works once.
    let again = come_back(&logins, &page, "good");
    assert_eq!(again.status, StatusCode::BAD_REQUEST);
    assert!(again.receipt().is_none() && logins.turned_down().is_empty());
}

#[test]
fn the_receipt_goes_only_to_the_browsers_own_device() {
    let provider = FakeProvider::start();
    let logins = provider.logins("secret");
    let back_by = |back| {
        let Begun { state, url } = logins.begin("fake", back).unwrap();
        let came = come_back(&logins, &url, "good");
        for (name, value) in [
            (header::CACHE_CONTROL, "no-store"),
            (header::REFERRER_POLICY, "no-referrer"),
        ] {
            assert_eq!(came.headers[name], value);
        }
        (state, came)
    };
    let to = |came: &CameBack| came.headers[header::LOCATION].to_str().unwrap().to_owned();

    let (state, came) = back_by(BACK);
    let start = format!("http://127.0.0.1:4321/login?state={state}&receipt=");
    assert!(to(&came).starts_with(&start));

    // A phone's page goes to the app, and has a link to it for a browser that
    // waits for a tap.
    let (state, came) = back_by(ComeBack::App);
    assert_eq!(came.status, StatusCode::OK);
    assert!(came.receipt().is_none());
    let address = format!("hallofworlds://login?state={state}&receipt=");
    for start in ["<a href=\"", "location.replace(\""] {
        let start = format!("{start}{address}");
        let kept = came.page.split_once(&start).unwrap().1;
        assert_eq!(&kept[64..65], "\"");
        let receipt = LoginReceipt::from_hex(&kept[..64]).unwrap();
        // The same one in both, which works once.
        let first = start.starts_with("<a");
        assert_eq!(logins.redeem(&receipt, &state).is_some(), first);
    }

    // A page keeps it in the browser, under the login's own key.
    let (state, came) = back_by(ComeBack::Page);
    assert_eq!(came.status, StatusCode::OK);
    assert!(came.receipt().is_none());
    let start = format!("localStorage.setItem(\"{}\", \"", receipt_key(&state));
    let kept = came.page.split_once(&start).unwrap().1;
    let receipt = LoginReceipt::from_hex(&kept[..64]).unwrap();
    assert!(logins.redeem(&receipt, &state).is_some());
}

#[test]
fn a_login_that_goes_wrong_comes_back_with_why() {
    let provider = FakeProvider::start();
    let logins = provider.logins("secret");
    for (code, query) in [
        ("unverified", None),
        ("unknown", None),
        ("", Some("error=access_denied")),
    ] {
        let Begun { state, url: page } = logins.begin("fake", BACK).unwrap();
        let back = match query {
            Some(query) => come_back_with(&logins, &format!("state={state}&{query}")),
            None => come_back(&logins, &page, code),
        };
        assert_eq!(back.status, StatusCode::BAD_REQUEST);
        assert!(back.receipt().is_none());
        assert_eq!(logins.turned_down()[0].state, state, "{code}");
    }
    assert_eq!(
        come_back_with(&logins, "state=made-up&code=good").status,
        StatusCode::BAD_REQUEST
    );
    assert_eq!(come_back_with(&logins, "").status, StatusCode::BAD_REQUEST);
    // Given up on, it can't be finished.
    let state = logins.begin("fake", BACK).unwrap().state;
    logins.forget(&state);
    let query = format!("state={state}&code=good");
    let back = come_back_with(&logins, &query);
    assert_eq!(back.status, StatusCode::BAD_REQUEST);
    // Nor once it only waits for its game.
    let Begun { state, url } = logins.begin("fake", BACK).unwrap();
    let receipt = come_back(&logins, &url, "good").receipt().unwrap();
    logins.forget(&state);
    assert!(logins.redeem(&receipt, &state).is_none());
}

#[test]
fn a_provider_that_cant_be_reached_is_left_out() {
    let closed = TcpListener::bind("127.0.0.1:0").unwrap();
    let issuer = format!("http://127.0.0.1:{}", closed.local_addr().unwrap().port());
    drop(closed);
    let settings = ProviderSettings {
        issuer,
        ..FakeProvider::start().settings()
    };
    let callback = "http://localhost/login/callback".to_owned();
    let setup = Setup {
        oidc: vec![settings],
        ..Setup::default()
    };
    assert!(Logins::start(setup, callback, LoginSecret::new("s")).is_none());
}

#[test]
fn a_client_secret_can_come_from_a_file() {
    let folder = TestFolder::new();
    std::fs::create_dir_all(&folder.0).unwrap();
    let file = folder.0.join("google_secret");
    std::fs::write(&file, "from a file\n").unwrap();
    let path = file.display().to_string();
    let (providers, warnings) = providers_from(&variables(&[
        ("HOW_OIDC_GOOGLE_CLIENT_ID", "id"),
        ("HOW_OIDC_GOOGLE_CLIENT_SECRET_FILE", &path),
        ("HOW_OIDC_BROKEN_CLIENT_ID", "id"),
        ("HOW_OIDC_BROKEN_CLIENT_SECRET_FILE", "nowhere/at/all"),
        ("HOW_OIDC_BROKEN_ISSUER", "https://auth.example.com"),
    ]));
    assert_eq!(providers.len(), 1);
    assert_eq!(providers[0].client_secret, "from a file");
    assert_eq!(warnings.len(), 1, "{warnings:?}");
    assert!(
        warnings[0].contains("broken logins are off"),
        "{warnings:?}"
    );
}
