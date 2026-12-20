# client: app_icon

The game window's icon (desktops, `cfg(desktop)`; Android's launcher icon is put in by `cargo xtask package-android`, the iOS app's by `cargo xtask package-ios` from `ios-icon-1024.png`, a full opaque square as iOS asks): the stylised HW, a large bronze W behind a smaller gold H, from the title font. The pictures are drawn by `cargo xtask app-icon` (`xtask/src/app_icon.rs`, design in `app_icon/svg.rs`) into `crates/client/assets/app_icon/` and kept in git. The program file's icon comes from `crates/client/build.rs` (`icon.ico`), the Mac app's from `icon.icns` (PNGs from 16 to 1024 pixels, put in the app by `cargo xtask package` on macOS), and the web page's from `index.html` (`icon-<size>.png`, `apple-touch-icon.png`), not from this module.

## Files

- `crates/client/src/app_icon/mod.rs`: `AppIconPlugin`, which runs nothing on the web.
- `crates/client/src/app_icon/set.rs`: `set_window_icon`, through winit (Bevy has no setting for it), once the primary window exists. On Windows it is loaded from the program file's resource (id 1) for the title bar and the taskbar. Elsewhere it is `icon-128.png`, built in with `include_bytes!`.

## Public API

- `AppIconPlugin`.

## Depends on

- Nothing of the game's: Bevy's `WINIT_WINDOWS` and the `winit` crate (desktops only, the same version as Bevy's).

## Notes

- macOS ignores window icons: the app's icon is `icon.icns`, which `cargo xtask package` puts in `Hall of Worlds.app` on macOS.
- To change the design, edit `xtask/src/app_icon/svg.rs` (colours, the H's size and place, the ring round it, the shadow), then run `cargo xtask app-icon` and commit the pictures.
