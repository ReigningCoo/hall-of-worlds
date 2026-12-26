# client: app_icon

The game window's icon (desktops, `cfg(desktop)`; Android's launcher icon is put in by `cargo xtask package-android`, the iOS app's by `cargo xtask package-ios` from `ios-icon-1024.png`, a full opaque square as iOS asks): a marble gate with gold runes and a planet inside. The pictures are made by `cargo xtask app-icon` (`xtask/src/app_icon.rs`, rounding their corners in `app_icon/picture.rs`) from the finished art in `tools/art/icon/` into `crates/client/assets/app_icon/` and kept in git, with the wiki's favicon and logo (`docs/assets/art/`). The program file's icon comes from `crates/client/build.rs` (`icon.ico`; for Windows targets on any system, with `llvm-rc` where it isn't built on Windows, and only a warning without it), the Mac app's from `icon.icns` (PNGs from 16 to 1024 pixels, put in the app by `cargo xtask package` on macOS), and the web page's from `index.html` (`icon-<size>.png`, `apple-touch-icon.png`), not from this module.

## Files

- `crates/client/src/app_icon/mod.rs`: `AppIconPlugin`, which runs nothing on the web.
- `crates/client/src/app_icon/set.rs`: `set_window_icon`, through winit (Bevy has no setting for it), once the primary window exists. On Windows it is loaded from the program file's resource (id 1) for the title bar and the taskbar. Elsewhere it is `icon-128.png`, built in with `include_bytes!`. On Windows it also shows the window, which `main` makes hidden: shown without an icon, even for a moment, the taskbar can keep a blank one. It runs in `PostUpdate`, so `Update` systems first see the window visible the frame after (`dev_tools/background.rs` relies on it).

## Public API

- `AppIconPlugin`.

## Depends on

- Nothing of the game's: Bevy's `WINIT_WINDOWS` and the `winit` crate (desktops only, the same version as Bevy's).

## Notes

- macOS ignores window icons: the app's icon is `icon.icns`, which `cargo xtask package` puts in `Hall of Worlds.app` on macOS.
- Up to 64 pixels the art is drawn simply (`tools/art/scripts/icons.py`), and from 128 it is the Blender render: never shrink the render for a small size.
- To change the design, change the pictures in `tools/art/icon/` (its `README.md` says how they were made), then run `cargo xtask app-icon` and commit both. A test checks that they match.
