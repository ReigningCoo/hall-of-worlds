//! The standalone Hall of Worlds server: a headless Bevy app (no window)
//! running `ServerPlugin` at a fixed tick rate, with clients connecting over
//! WebSockets (`NetworkPlugin`), which also serves the web client.
//!
//! `hall-of-worlds-server --health` asks a server already running here (on
//! `HOW_ADDRESS`) whether it is well, and exits with 0 if it is: Docker's
//! HEALTHCHECK.
//!
//! Set by environment variables:
//!
//! - `HOW_ADDRESS`: the plain port (default `0.0.0.0:24690`), which only answers
//!   that connections must be secure, unless `HOW_BEHIND_PROXY` is on.
//! - `HOW_TLS_ADDRESS`: the secure port for HTTPS and `wss://` (default
//!   `0.0.0.0:24691`).
//! - `HOW_BEHIND_PROXY`: `true` also serves everything on the plain port, for a
//!   reverse proxy to reach. The secure port stays open.
//! - `HOW_CONNECTION_LIMIT`: the most connections open at once (default 800, 0
//!   for no limit), and `HOW_ADDRESS_CONNECTION_LIMIT` the most playing from
//!   one public address (default 100, 0 for no limit), which may have four
//!   times as many connections in all, for downloading the game. Behind a proxy, addresses are only told
//!   apart by the header `HOW_PROXY_ADDRESS_HEADER` names, if it is set.
//! - `HOW_DISABLE_SSL`: `true` doesn't open the secure port or set up a
//!   certificate. It needs `HOW_BEHIND_PROXY`, or the server refuses to start.
//! - `HOW_TLS_CERTIFICATE` and `HOW_TLS_KEY`: the paths of your own PEM
//!   certificate and private key. Without them, a self-signed certificate is
//!   made and kept in the data folder.
//! - `HOW_LETS_ENCRYPT_DOMAIN`: get a certificate for this domain from Let's
//!   Encrypt, which accepts its terms. The domain's public port 443 must reach
//!   the secure port. A self-signed certificate is used until it comes.
//! - `HOW_LETS_ENCRYPT_EMAIL`: where Let's Encrypt can write to you (optional).
//! - `HOW_DEBUG_LETS_ENCRYPT_STAGING`: `true` uses Let's Encrypt's test service,
//!   whose certificates nobody trusts, to try things without its rate limits.
//! - `HOW_UPNP`: `true` asks the router to forward the secure port (443 with
//!   Let's Encrypt) while the server runs. Ignored, with a warning, behind a
//!   reverse proxy.
//! - `HOW_TLS_NAMES`: names and addresses a made certificate covers as well as
//!   this machine, separated by commas.
//! - `HOW_WEB`: the web client's folder (`trunk build`'s `dist`) to
//!   serve; without it, only the game's WebSockets are served. The last few
//!   builds served are kept in the data folder's `web-history`, for deltas.
//! - `HOW_DATA`: where to save (default: the user's data
//!   folder).
//! - `HOW_GUESTS`: `true` (the default) lets clients play without an account.
//!   `false` only lets in those logging in through a provider, if there are any.
//! - `HOW_GUEST_MODE`: `true` treats every client as a guest, leaving out
//!   providers whatever else is set (for trying things out, too).
//! - `HOW_OIDC_<NAME>_CLIENT_ID` and `HOW_OIDC_<NAME>_CLIENT_SECRET`: logging in
//!   through that provider's website (OIDC), with `HOW_OIDC_<NAME>_ISSUER` (not
//!   needed for `GOOGLE`) and `HOW_OIDC_<NAME>_LABEL`, what players see it called.
//!   Any that can't be used are warned about and left out.
//! - `HOW_LOGIN_URL`: the address players reach the server at, which providers
//!   send them back to (default `https://` and `HOW_LETS_ENCRYPT_DOMAIN`).
//! - `HOW_LOGIN_SECRET`: what email addresses are hashed with, the same for
//!   every server sharing players; made and kept in the data folder if unset.
//! - `HOW_STATS_SECRET`: the key `/_stats` asks for; made and kept in the data
//!   folder's `stats-key.txt` if unset.
//! - `HOW_DEBUG_TOOLS`: `true` accepts dev tools messages from anyone connected.
//! - `HOW_DEBUG_MEMLOG`: `true` logs the web page's memory log (`/_memlog`, sent
//!   by a page opened with `?memlog`) as `memlog` lines.
//! - `HOW_SERVER_NAME`: what the server calls itself (default `Hall of Worlds`).
//! - `HOW_PLAYER_LIMIT`: the most players at once (default 0, no limit).
//! - `HOW_GROUP_SIZE`: the most in a group, its players' hirelings and
//!   pending invites counted (default 6, at least 2).
//! - `HOW_ALL_POIS_KNOWN`: `true` lets every character know of every place on
//!   the world map, for a more relaxed game; by default all but towns are
//!   hidden until found.
//! - `HOW_DIFFICULTIES`: the difficulties characters may have, as names
//!   separated by commas (`Easy`, `Normal`, `Hard`, `Ironman`); all of them if
//!   blank or unset. Unknown names are warned about and ignored.
//! - `HOW_IDLE_MINUTES`: minutes a player may do nothing before being
//!   disconnected (default 15, 0 for never).
//! - `HOW_STACK_GRAMS_PER_CELL`: the most a stack of items may weigh for each cell
//!   it takes up, in grams (default 2000).
//! - `HOW_STACK_MAX`: the most items in one stack (default 99).
//! - `HOW_MODS`: the folder of the server's mods (default: `mods` in the data
//!   folder); `herbs/*.ron` in it add herbs or replace the game's by key, and
//!   `behaviours/*.ron` replace races' behaviours.
//! - `LOG_LEVEL`: how much to log (see `environment`); `debug` adds every
//!   connection's every round trip, for looking into network trouble.

use std::env;
use std::net::SocketAddr;
use std::process;

use server::{
    ConnectionLimits, DEFAULT_WORLD_SEED, IDLE_MINUTES, Logins, NetworkPlugin, Security,
    ServerName, ServerOptions, StatsKey, UpnpChoice, UpnpPlugin, WebClient, check_health,
    debug_api::DebugApiPlugin, default_data_folder, headless_app, log_plugin, option_on,
};
use shared::group::{DEFAULT_GROUP_SIZE, LEAST_GROUP_SIZE};
use shared::world::WorldSeed;

const DEFAULT_ADDRESS: &str = "0.0.0.0:24690";

fn main() {
    let address: SocketAddr = env::var("HOW_ADDRESS")
        .unwrap_or_else(|_| DEFAULT_ADDRESS.into())
        .parse()
        .expect("HOW_ADDRESS is an address and port, such as 0.0.0.0:24690");
    if env::args().nth(1).as_deref() == Some("--health") {
        match check_health(address) {
            Ok(()) => process::exit(0),
            Err(error) => {
                eprintln!("{error}");
                process::exit(1);
            }
        }
    }
    let data = default_data_folder();
    // Past builds of the web client are kept beside the saves, to send
    // browsers that have one only what changed.
    let web = env::var_os("HOW_WEB").map(|files| WebClient {
        files: files.into(),
        history: Some(data.join("web-history")),
    });
    let security = Security::from_environment(&data).unwrap_or_else(|error| {
        // Logging hasn't started yet.
        eprintln!("{error}");
        process::exit(1);
    });
    let limits = ConnectionLimits::from_environment().unwrap_or_else(|error| {
        eprintln!("{error}");
        process::exit(1);
    });
    let upnp = UpnpPlugin::from_environment(&security);
    let guests = option_on("HOW_GUESTS", true);
    let guest_mode = option_on("HOW_GUEST_MODE", false);
    let dev_tools = option_on("HOW_DEBUG_TOOLS", false);
    let lockdown = option_on("HOW_LOCKDOWN", false);
    let all_pois_known = option_on("HOW_ALL_POIS_KNOWN", false);
    let player_limit = match env::var("HOW_PLAYER_LIMIT") {
        Ok(limit) => limit.trim().parse().unwrap_or_else(|_| {
            eprintln!("HOW_PLAYER_LIMIT is a number of players, 0 for no limit, not {limit:?}");
            process::exit(1);
        }),
        Err(_) => 0,
    };
    let group_size = match env::var("HOW_GROUP_SIZE") {
        Ok(size) => match size.trim().parse::<u8>() {
            Ok(size) if size >= LEAST_GROUP_SIZE => size,
            _ => {
                eprintln!("HOW_GROUP_SIZE is a number of players, at least 2, not {size:?}");
                process::exit(1);
            }
        },
        Err(_) => DEFAULT_GROUP_SIZE,
    };
    let idle_minutes = match env::var("HOW_IDLE_MINUTES") {
        Ok(minutes) => minutes.trim().parse().unwrap_or_else(|_| {
            eprintln!("HOW_IDLE_MINUTES is a number of minutes, 0 for never, not {minutes:?}");
            process::exit(1);
        }),
        Err(_) => IDLE_MINUTES,
    };
    let mut app = headless_app(
        WorldSeed::new(DEFAULT_WORLD_SEED),
        ServerOptions {
            dev_tools,
            claims: true,
            exit_without_host: false,
            pausable: false,
            guests,
            player_limit,
            idle_minutes,
            lockable: true,
            lockdown,
            all_pois_known,
            group_size,
            ..Default::default()
        },
        Some(data.clone()),
    );
    if let Ok(name) = env::var("HOW_SERVER_NAME") {
        app.insert_resource(ServerName(name));
    }
    app.add_plugins(log_plugin());
    // Once logging has started, so what goes wrong is logged.
    let logins = if guest_mode {
        bevy::log::info!("Guest mode (HOW_GUEST_MODE): everyone plays as a guest");
        None
    } else {
        Logins::from_environment(&data).unwrap_or_else(|error| {
            bevy::log::error!("{error}");
            process::exit(1);
        })
    };
    if logins.is_none() && !guests {
        bevy::log::warn!(
            "HOW_GUESTS is false, but there is no other way to log in: guests are let in"
        );
    }
    {
        let mut options = app.world_mut().resource_mut::<ServerOptions>();
        // HOW_DISCORD_ONLY and HOW_DISCORD_SERVER_ID let no guests in,
        // whatever HOW_GUESTS says: a guest can't be on the Discord server.
        let discord_only = logins
            .as_ref()
            .is_some_and(|logins| logins.discord_only() || logins.requires_member());
        options.guests = (guests || logins.is_none()) && !discord_only;
    }
    if let Some(logins) = &logins {
        app.insert_resource(logins.clone());
    }
    let stats = StatsKey::from_environment(&data).unwrap_or_else(|error| {
        bevy::log::error!("{error}");
        process::exit(1);
    });
    app.add_plugins((
        NetworkPlugin {
            address,
            web,
            security,
            logins,
            stats: Some(stats),
            limits,
        },
        // After the log plugin, so what it says is logged.
        DebugApiPlugin { port_offset: 0 },
    ));
    match upnp {
        UpnpChoice::Forward(plugin) => {
            app.add_plugins(plugin);
        }
        UpnpChoice::BehindProxy => bevy::log::warn!(
            "HOW_UPNP is ignored behind a reverse proxy (HOW_BEHIND_PROXY): forward the proxy's port instead"
        ),
        UpnpChoice::Off => {}
    }
    // Once logging has started, so unknown names are warned about.
    if let Some(allowed) = server::difficulties_from_environment() {
        let mut options = app.world_mut().resource_mut::<ServerOptions>();
        options.difficulties = allowed;
        options.difficulties_fixed = true;
    }
    bevy::log::info!(
        "Difficulties allowed: {}",
        app.world().resource::<ServerOptions>().difficulties.names()
    );
    bevy::log::info!("Saving in {}", data.display());
    if dev_tools {
        bevy::log::warn!(
            "Debug tools are on for everyone (HOW_DEBUG_TOOLS): anyone connected can teleport and change the world"
        );
    }
    // The simulation runs on this thread: ahead of others when the CPU is busy.
    server::raise_this_thread();
    app.run();
}
