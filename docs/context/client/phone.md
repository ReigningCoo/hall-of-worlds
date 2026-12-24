# phone

What phones and tablets (Android and iOS) need of their own: keeping the interface out of the screen's notch, camera hole, rounded corners and bars (the safe area), Android's Java side for the rest of the client, and opening iOS's pages on the main thread. Other modules do their own mobile parts behind `cfg(mobile)` (opening the browser in `common`, the clipboard and on-screen keyboard in `widgets`, pausing in `system_menu`, silence in `sound`). Adds nothing but an empty `SafeArea` on desktops and in browsers.

## Files

- `crates/client/src/phone/mod.rs`: `PhonePlugin`: `SafeArea`; on Android `insets_android::read_insets`, on iOS `insets_ios::read_insets` and `open_pages` (calls `common::open_waiting_pages` on the main thread, `NonSendMarker`), both `Update`; on both `fit::fit_documents` in `PostUpdate` before UI layout.
- `safe_area.rs`: `SafeArea` (physical pixels from each edge), `in_ui_pixels` (by the window's scale factor and `UiScale`), `clear_of_corners` (iOS: with a home bar's inset at the bottom and none at the sides, a curved iPad, the top is at least as far in as the bottom), `pushed_in` (a root's sides in pixels moved in, `%` and `Auto` left alone). Unit tests.
- `fit.rs`: `fit_documents`: every document that is a root of its own and placed absolutely (`dom::top_strip`, `bottom_strip`: the HUD pieces) moved in by the safe area, keeping its own sides (`Unfitted`) to move it again when the safe area or interface size changes. A `WholeWindow` document is left alone. Moving panels and dialogs are the widgets' and stay where put (their first place is kept in from the safe area by `widgets`' `place_panels`).
- `java.rs` (Android): `with_activity(call)`: JNI (`jni` 0.21) with the game's activity from Bevy's `ANDROID_APP`, on any thread (attached for the call), in a local frame, a Java exception logged and cleared.
- `opened_android.rs`: `MainActivity.openedAt`'s Rust side (found by its name in the library): the `hallofworlds://login` address that opened the app, handed to `common`'s `browser::app_address`. How a login in the browser comes back (`connection`'s `come_back/phone.rs`); holds a receipt, so never logged.
- `insets_android.rs`: the decor view's root `WindowInsets` for system bars and the display cutout, read once a second (`MainActivity` asks for `shortEdges`, so the game draws into the cutout).
- `insets_ios.rs`: the UIKit view's `safeAreaInsets` (from winit's window handle, on the main thread) times the scale factor, `clear_of_corners`, every frame.

## Public API

- `SafeArea` (resource): the insets now, in physical pixels; all 0 off phones.
- `WholeWindow` (component): on a document placed by the whole window's measures, which the safe area must not move.
- `java::with_activity` (`pub(crate)`, Android only): for `common`'s browser and `widgets`' clipboard.

## Depends on

- `dom`: `Document`, to find the documents to fit.
- `common`: `open_waiting_pages` (iOS), `browser::app_address::app_opened_at` (Android).

## Used by

- `common` (`browser/android.rs`) and `widgets` (`clipboard/android.rs`): `java::with_activity`.
- `widgets` (`moveable/place.rs`): `SafeArea`, moving panels' first place kept in from the edges as the HUD's documents are.
- `minimap`: `WholeWindow` on the full map (its clicks are worked out from the window's middle), `SafeArea` for the suns and moons round the minimap.

## Notes

- iOS doesn't say how curved the corners are (`_displayCornerRadius` is private, iOS 26's corner adaptation undocumented), so `clear_of_corners` goes by the home bar: iPads with a home button have square corners.
- Logging in needs the connection that began it. On Android the game is in the background meanwhile, its socket thread still answering the server; if the system puts it to sleep for more than 30 s, the server drops it and the player is asked to log in again. On iOS the game stays open behind the sheet, unless the player goes to another app.
- Built only in CI (the Build and Nightly workflows): none of the Android or iOS code is compiled on Windows, so check those jobs after changing it.
- Phones and tablets start `BorderlessFullscreen` (`main` in `lib.rs`), never windowed: winit's iOS backend makes its view the size Bevy asks for (1280 × 720 points by default) rather than the screen's, so on an iPad the right of the game was off screen. `common`'s window placing and following are desktop only.
- Android surface loss on resume is Bevy's (bevy_winit drops the window's handle on suspend and makes a new window on resume); nothing here.
