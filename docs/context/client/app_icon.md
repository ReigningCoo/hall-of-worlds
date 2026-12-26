# client: app_icon

The game window's icon (desktops, `cfg(desktop)`; Android's launcher icon is put in by `cargo xtask package-android`, the iOS app's by `cargo xtask package-ios` from `ios-icon-1024.png`): a gate whole on the left and burnt on the right, with a planet inside, cut out with a thin dark line and nothing round it. Phones need full opaque squares, so theirs have the gate on near-black: `ios-icon-1024.png` and `apple-touch-icon.png`, and `android-icon-256.png` with room to cut a circle. The pictures are made by `cargo xtask app-icon` (`xtask/src/app_icon.rs`) from the finished art in `tools/art/icon/` into `crates/client/assets/app_icon/` and kept in git, with the wiki's favicon and logo (`docs/assets/art/`). The program file's icon comes from `crates/client/build.rs` (`icon.ico`, with every size Windows asks for at its usual scalings, as it blurs one it has to stretch or shrink; for Windows targets on any system, with `llvm-rc` where it isn't built on Windows, and only a warning without it), the Mac app's from `icon.icns` (PNGs from 16 to 1024 pixels, put in the app by `cargo xtask package` on macOS), and the web page's from `index.html` (`icon-<size>.png`, `apple-touch-icon.png`), not from this module.

## Files

- `crates/client/src/app_icon/mod.rs`: `AppIconPlugin`, which runs nothing on the web.
- `crates/client/src/app_icon/set.rs`: `set_window_icon`, through winit (Bevy has no setting for it), once the primary window exists. On Windows it is loaded from the program file's resource (id 1) at exactly the sizes the title bar and the taskbar show (16 and 24, times the screen's scaling): Windows' default size is another, which the taskbar then blurs. Elsewhere it is `icon-128.png`, built in with `include_bytes!`. On Windows it also shows the window, which `main` makes hidden: shown without an icon, even for a moment, the taskbar can keep a blank one. It runs in `PostUpdate`, so `Update` systems first see the window visible the frame after (`dev_tools/background.rs` relies on it).

## Public API

- `AppIconPlugin`.

## Depends on

- Nothing of the game's: Bevy's `WINIT_WINDOWS` and the `winit` crate (desktops only, the same version as Bevy's).

## Notes

- macOS ignores window icons: the app's icon is `icon.icns`, which `cargo xtask package` puts in `Hall of Worlds.app` on macOS.
- Up to 96 pixels the art is drawn simply at each size (`tools/art/scripts/icons.py`), and from 128 it is cut from the Blender renders: never shrink one for a small size.
- To change the design, change the pictures in `tools/art/icon/` (its `README.md` says how they were made), then run `cargo xtask app-icon` and commit both. Tests check that they match.
