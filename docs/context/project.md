# Project

How the repository is laid out, built, tested, packaged and published, and why. Rules every chat follows (testing before merging, file size, documentation, development copies) are in `CLAUDE.md`; this file has the facts behind them. Code structure and the design are in the module context files and `docs/context/design/`.

## Layout

| Path | What it holds |
| --- | --- |
| `crates/shared` | Library, plain Rust, no Bevy: rules and world generation |
| `crates/client` | Bevy app: a library, started by the binary `hall-of-worlds`, the browser build and the phone apps |
| `crates/server` | Library and binary `hall-of-worlds-server`, native only; also `hall-of-worlds-arena` ([arena.md](server/arena.md)) |
| `crates/web_delta` | Delta downloads of the web client, native only ([web_delta.md](web_delta/web_delta.md)) |
| `xtask` | The helper commands below |
| `mobile/android`, `mobile/ios` | The app projects around the client library |
| `index.html`, `Trunk.toml`, `web/` | The browser build and its page's loading bar |
| `docs/` | The players' and hosts' wiki; `docs/context/` is left out of it |
| `spare_assets/` | Art kept but never shipped: whole icon and tile sets, MakeHuman's meshes. Its `README.md` lists sources |
| `tools/` | Python scripts run by hand: the town atlas and the music's SoundFont |
| `tools/art/` | The logo, banner and link preview: the icon's finished pictures and what made them in Blender (its `README.md`) |
| `scenarios/` | Files of debug API calls for `cargo xtask scenario` |

- **Bevy's default features are off for the workspace.** The client turns them on; the server stays headless. `bevy_remote` is pinned to Bevy's exact version (`=0.20.0`): raise them together.
- **The client is an rlib only.** `xtask` asks for the `cdylib` (Android) or `staticlib` (iOS) itself, as listing them would make every desktop build link a second large library.
- **The server's `listen` feature** is its networked side, on by default. The client uses it on desktops, so players can open their game to others, and leaves it out on phones.
- **`cfg(mobile)` and `cfg(desktop)`** are set for the client by its `build.rs`, which also gives the Windows program its name, version and icon.
- **Saved data** is outside the repository, in `Hall of Worlds/server` and `Hall of Worlds/client` in the user's data folder. `HOW_DATA` moves the server's, single player's too, and development runs must set it.
- **Cargo's target folder may be outside the checkout.** Never assume `target/debug`: ask `cargo metadata`, as `xtask` does.

## Building

- **Native first.** Day-to-day work uses the native build, which rebuilds about three times faster than the browser's. The browser is checked occasionally until the owner makes it a task.
- **Development builds** compile our code at optimisation level 1 and dependencies at 3, as Bevy is unusably slow without. They keep only line numbers as debug info, since no debugger is used and full info made each test program over 1 GB. Breakpoints work but variables can't be read; set `debug = true` under `[profile.dev]` locally for that. Windows links with Rust's own `rust-lld`, which is quicker.
- **Release builds** use thin LTO. The browser has its own profile, `web`, also thin: fat LTO needed about 15 GB of memory and GitHub's runners have 16, for a download 6% smaller.
- **Windows** needs the MSVC C++ build tools. **Linux** needs the alsa, udev, wayland and xkbcommon development packages (the workflows list them).
- **A networked server locally:** `trunk build`, then `HOW_WEB=dist cargo run -p server`, and open https://localhost:24691. The browser warns of the self-signed certificate. A native client joins with `HOW_SERVER=wss://localhost:24691/ws`. `LOG_LEVEL=debug` logs every round trip.
- **VSCode:** tasks run, build and test; F5 debugs the native build through CodeLLDB; rust-analyzer uses clippy and its own target folder.

## Helper commands

`cargo xtask <task>`. They are Rust, not scripts, so they are the same on Windows and Unix.

| Task | What it does |
| --- | --- |
| `test [--all]`, `lint` | The checks below; `lint` leaves out the tests, the creature shapes and the `tmp.` check |
| `sizes` | Lowers entries in `xtask/large-files.txt` after files shrink; never adds or raises one |
| `hooks` | Turns on the pre-commit hook, which runs `lint` |
| `latest` | A debug build with the debug API (port 15712) in `latest/`, with `play.cmd`, for the owner to start |
| `api`, `scenario` | One call, or a file of calls, to a running game ([debug-api.md](debug-api.md)) |
| `package` | Release client, server and `assets/` in `package/`; a `.dmg` on macOS |
| `package-android`, `package-ios` | The phone apps; `package-ios --simulator` makes only the simulator's, with no signing secrets |
| `notarize-macos`, `upload-ios` | Apple's notary, and TestFlight |
| `compress-web`, `web-deltas` | Brotli copies and deltas of a browser build |
| `icons`, `textures`, `app-icon` | Draw or download the shipped art from its lists and sources; `app-icon` makes the wiki's logo and favicon too |
| `shapes` | Measures creature shapes from the MakeHuman meshes, for copying into `shared::body` |
| `wiki [--pictures]` | Writes the wiki pages made from the game's data |
| `fight`, `arena` | Balance: how long fights last, and training mobs' brains |

## Checks

`cargo xtask test` is the real test before merging, as GitHub only type-checks. In order:

1. Formatting, then clippy with warnings as errors: native, native with the debug API, the server without `listen`, and the client for wasm. The Android client too when `ANDROID_NDK_HOME` is set, otherwise it says it skipped it.
2. The tests, with the debug API. A crate's test program is skipped when it and the files its tests read are unchanged since it last passed. **When a test starts reading a new file or folder, add it to `RUN_TIME_DATA`** in `xtask/src/test_cache/key.rs`, or the test may be skipped wrongly. `--all`, or `CI` being set, runs everything. What every Windows link changes (link times, checksum and debug file id: `link_fields.rs`) doesn't count as a change, or relinking the same code would rerun every test; a program not laid out exactly as expected is compared whole, so a surprise only runs tests needlessly.
   **Comments don't run tests again.** They move line numbers, which changes the program, so each program also has a second key (`token_key.rs`), made from everything it is built from: the tokens of every Rust file in the compiler's `.d` lists, without comments or layout, other files whole, then manifests, `Cargo.lock`, compiler, features, profile, cargo's settings and variables. It is skipped if either key has passed. Anything missing or unsure means no second key, and the output says why.
   - Doc comments only count where a macro could use them. A new derive or attribute macro is taken to until it is listed in `attributes.rs`: check first that it ignores them.
   - A test that reads the crates' own sources goes in `SOURCE_TESTS` (`readers.rs`), in a file of its own with nothing `pub`; those tests run whenever that text changes. An unlisted one is noticed by the paths and macros it is written with, and the crate then goes by the program alone.
   - "Something else built ..." means a plain `cargo` command made a library, so what it was compiled from isn't known. It rights itself when that crate is next compiled by `cargo xtask test`, or after `cargo clean -p <crate>`. `web_delta`, which `cargo xtask` is built with, and build scripts are compiled again by themselves when that happens.
   - `xtask` itself always goes by its program. Wrapping a line can add a comma, which is a token, so that runs the tests.
   The longest single test decides how long its program takes, so make a level or a server visit once per test rather than in a loop, and share out many slow cases (`item_art/tests/side_by_side.rs`).
   The client's, server's and arena's programs (`test = false`) and every library's doc tests (`doctest = false`) aren't built, as they have none.
3. File size: 300 lines at most, tests not counted. `xtask/large-files.txt` has no exceptions in it now.
   Then `xtask/src/untested.rs`: no test, `mod name;` or `include!` in a program with `test = false` (its code belongs in the library), and no doc test in a library with `doctest = false`, as neither would ever run.
4. The browser rules below, the two Dockerfiles being in step, every listed icon and texture being present with nothing extra, and measured creature shapes still matching their sources.
5. No `tmp.` debug API methods left.

## What the browser can't do

Native hides these mistakes, and each has stopped the web build before:

- **Every uniform struct is a multiple of 16 bytes**, padded with unused `f32`s in the shader and in Rust.
- **Render targets use `Srgb` formats.** Bevy adds a second view to plain ones, which WebGL 2 lacks.
- **Shaders use no** storage buffers or textures, compute, `textureNumLevels`, `textureNumSamples`, `textureGather` or cube map arrays. Counts go in uniforms.
- **Never change an asset every frame** (a material's time, a repainted picture). Bevy uploads it again each time and browsers fall behind freeing the old ones, which crashed iOS Safari. Animate in the shader by its clock, and compare with `get` before `get_mut`, which alone marks an asset as changed. This one is not checked by `lint`.
- **No asset `.meta` files.** The client never looks for them, as each lookup was a failed request in the browser. Change `AssetMetaCheck::Never` if any are ever added.

`lint` checks the first three by reading the source.

## Browser downloads

- **The program is one file, not split.** The browser target has no dynamic linking, and `wasm-split` renumbers its pieces on nearly any change, so updates would download as much as before.
- **Brotli copies** are made once per build, and the server sends them to browsers that take them. Files with a hash in their name are cached for a year; everything else is checked each visit.
- **Deltas** send only what changed since a build the browser already has. The server makes them from the last three builds it served, and Nightly adds ones made beforehand. A delta works only from the exact bytes published, so never make one from a rebuild.
- **The app is built in steps**, so the page can draw while the game starts ([loading_screen.md](client/loading_screen.md)).

## Assets

- **Assets ship as files beside the program**, not inside it, so art can be replaced without rebuilding. Every native release must include `assets/`. Fonts are the exception and are built in. Debug builds read the source folder, unless an `assets` folder lies beside the program.
- **Third-party art** needs an entry in `crates/client/assets/ATTRIBUTION.md` and `docs/credits.md`. `cargo xtask textures` writes the texture authors into both. The monster tiles are to be replaced by commissioned art.
- **Only what the code names is shipped.** An icon is added to `xtask/icons.txt` and drawn from `spare_assets/`; a texture is added to `xtask/textures.ron`.

## Docker

- **Two files make one image.** `Dockerfile` builds everything inside Docker, for building it yourself. `Dockerfile.github` copies in what the workflow compiled on the runner, as Docker's build caches don't survive between GitHub's runs. Everything after their `Same in` line must match, which `lint` checks. Build steps (Trunk's version, the build and compress commands) are kept the same by hand in `Dockerfile`, `docker.yml` and usually `build.yml`.
- **x86-64 only.** ARM can be added later under the same tags. The base is `debian:trixie-slim`. The workflow's runner is pinned to `ubuntu-24.04`, as the server must not be linked against a newer glibc than the image has.
- **One process** serves the browser client and the game on one port. Ports, certificates and settings are in [the hosting pages](../hosting/index.md).
- **`PUID` and `PGID`** (1000 by default) choose who the server runs as. The image starts as root, gives `/data` to that user and drops to them. Started as any other user, it changes nothing and stops with a message if `/data` can't be written.
- **Saves are in `/data`.** The server saves everyone on SIGTERM. The health check is the server's own `--health`, so the image needs no curl.
- **It can't be tried locally**, so take extra care with changes to it.

## GitHub workflows

Every action runs on Node 24, and Linux jobs are pinned to `ubuntu-24.04` so that GitHub moving `latest` changes nothing.

| Workflow | When | What |
| --- | --- | --- |
| Check (`test.yml`) | PRs ready for review, and `master` | `cargo check --release --workspace` on Linux only |
| Docker | Each merge, unless only `docs/` changed | Publishes `:latest` and `:sha-<commit>`; by hand on a branch, only the second |
| Build | By hand, any branch | Every platform's build as artifacts |
| Nightly | 04:00 UTC, if there is anything new | Every platform's build as one pre-release, TestFlight, and `:nightly` |
| Nightly retry | After a failed Nightly | Reruns it only when GitHub never gave a job a runner |
| Docs | `docs/` changes | Builds the wiki, and publishes it from `master` |
| Discord | Merges, builds and releases | Posts to the project's channel, if the webhook secret is set |

- **CI is kept small on purpose (owner):** the full checks on three systems for every PR were too much work. They can be brought back later. The required check is still called "All tests passed", which auto-merge waits for.
- **Drafts are skipped**, so keep a PR a draft while working on it. GitHub's merge queue isn't available to personal repositories.
- **A Docker build is never cancelled** by a newer merge, which waits. Cancelled builds saved no cache, so none ever finished.
- **If Ubuntu's package servers fail**, workflows try once more from another mirror. Keep this (owner).
- **Nightly publishes everything at once or nothing (owner),** so players' builds always match the `:nightly` server. It takes the browser client and server from the `:latest` image rather than building them again, adds deltas from the last 7 nightlies, and keeps the newest 14 pre-releases. A failed notarization or TestFlight upload doesn't hold a night back.
- **`:latest` gets no ready-made deltas**, as it changes too often for them to help.

## Signing and the apps

Signing secrets are GitHub secrets, by name only here. With none set, as on forks, builds are unsigned or use a debug key. With only some set, the build refuses. A script checks the Apple ones before compiling, so a bad one fails in seconds.

- **Android:** Android 12 (API 31) and newer, 64-bit ARM, landscape. A Gradle project around the library, with no Gradle wrapper. Signed by `ANDROID_KEYSTORE_BASE64`, `ANDROID_KEYSTORE_PASSWORD`, `ANDROID_KEY_ALIAS` and `ANDROID_KEY_PASSWORD`.
- **iOS and iPadOS:** iOS 15 and newer, 64-bit ARM, landscape. The simulator's app is for the kind of Mac it is built on, Intel or Apple silicon (GitHub's). XcodeGen writes the Xcode project on each build, as the real one is large and unreadable in review. It goes to TestFlight's internal testers only, with no App Store listing (owner). Signed by `IOS_CERTIFICATE_P12_BASE64`, `IOS_CERTIFICATE_PASSWORD`, `IOS_PROFILE_BASE64` and `IOS_TEAM_ID`; uploaded with `APP_STORE_CONNECT_KEY_ID`, `APP_STORE_CONNECT_ISSUER_ID` and `APP_STORE_CONNECT_KEY_BASE64`. The build number is the UTC time, so each is higher than the last.
- **macOS:** macOS 11 and newer, Intel and Apple silicon in one app, in a `.dmg` with the server beside it. It is distributed outside the App Store (owner), signed by `MACOS_CERTIFICATE_P12_BASE64` and `MACOS_CERTIFICATE_PASSWORD` with the same team, and notarized with the App Store Connect key.
- **Apple certificates** are `.p12` files made with 3DES and SHA-1, as macOS's keychain reads no newer kind.
- **There is no Mac to try builds on.** CI builds the Apple ones, checks the `.dmg` as a player's Mac would, and takes a screenshot if it can.
- **Phones differ** by `cfg` behind the same functions as desktops: clipboard, opening a browser, keyboard and safe area ([phone.md](client/phone.md)). Single player always pauses in the background there, and the server saves.

## Debug API

The rules are the owner's: its code can't be in a release (release builds with it refuse to compile), it starts only with `HOW_DEBUG_API`, it listens on localhost only, and a port already in use is logged rather than fatal. It works the game as a player does, so the server's checks still apply. Each module adds methods for what it owns. Temporary ones are named `tmp.` and must be removed or renamed before merging. How to use it: [debug-api.md](debug-api.md).

Where no API is needed, environment variables start the game in a chosen place and take a screenshot ([dev_tools.md](client/dev_tools.md)).

## Wiki

- **Jekyll with the Just the Docs theme**, built only by GitHub, as there is no Ruby here. How pages are written: [wiki-style.md](wiki-style.md).
- **Pages that list the game's things are made from its data** by `cargo xtask wiki`, since lists kept by hand drift. A test fails when they fall behind. This covers herbs, fruit, vegetables, fungi, weapons of every sort, shields, and the wood table.
- **Pictures are the game's own**, drawn through the debug API and checked in under `docs/assets/`. No screenshots of play.
- **What a player learns by playing is left off**: herbs' effects, fungi's poisons, cooked effects and hidden weapon parts.
- Tests also check the server's environment variables and the debug menu's entries against their pages.

## Licences

- The project is **CC BY-NC 4.0** (owner): free to share and change with credit, not for commercial use. It isn't an open-source licence, and Creative Commons advises against using it for software; the owner accepted both.
- Dependencies must still be open source, under an OSI-approved licence.
